//! CookieButton: it eats the cookie in three bites. Something behind it starts
//! watching you.

use gpui::{
    App, ClickEvent, Context, ElementId, FocusHandle, FontWeight, Hsla, IntoElement, RenderOnce,
    ShapedLine, SharedString, StatefulInteractiveElement, Styled, Task, Window,
    prelude::FluentBuilder, px,
};
use std::{f32::consts::TAU, rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, Pressable, wire};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, FocusRing, Glide, HEIGHT, Runs, V2, fill_icon, fill_polygons, focus_ring, font,
    grown, paint_text, painted_button, since, svg, text,
};
use crate::star_thief::{EASE_IN, frames, rounded_outline};
use crate::surface::{PressFrame, PressMotion, page_is_dark, paint_graded_surface, rgb_a};

type AcceptHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A cookie consent button that eats the cookie.
///
/// ```ignore
/// CookieButton::new("cookies").on_accept(|_, _| println!("accepted"))
/// ```
#[derive(IntoElement)]
pub struct CookieButton {
    id: ElementId,
    label: SharedString,
    accepted_label: SharedString,
    reset_after: Option<Duration>,
    disabled: bool,
    on_accept: Option<AcceptHandler>,
    on_click: Option<ClickHandler>,
}

impl CookieButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Accept cookies".into(),
            accepted_label: "We see you now".into(),
            reset_after: None,
            disabled: false,
            on_accept: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label once the cookie is gone.
    pub fn accepted_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accepted_label = label.into();
        self
    }

    /// How long before a fresh cookie appears. Leave it out to stay accepted.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = Some(reset_after);
        self
    }

    /// Fired on click, at the first bite.
    pub fn on_accept(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_accept = Some(Rc::new(handler));
        self
    }

    /// Fired before `on_accept`. Call `window.prevent_default()` to stop the bites.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

const PAD_LEFT: f32 = 12.0;
const PAD_RIGHT: f32 = 16.0;
const GAP: f32 = 8.0;
const ICON: f32 = 20.0;
const CORNER: f32 = 10.0;

const IN_OUT: Easing = Easing::EASE_IN_OUT;
const OUT: Easing = Easing::EASE_OUT;

const EATING: Duration = Duration::from_millis(900);
/// The eye has looked around and come to rest by then.
const LOOKED: f32 = 1.75;

/// `(x, y, radius)` on the icon's 24-unit grid.
type Circle = (f32, f32, f32);

/// When each bite is taken and the holes it leaves.
const BITES: [(f32, [Circle; 3]); 3] = [
    (
        0.07,
        [(21.0, 4.0, 6.2), (15.5, 2.0, 3.4), (22.5, 10.5, 3.2)],
    ),
    (0.37, [(3.0, 19.0, 7.0), (9.5, 22.0, 4.0), (1.5, 11.5, 3.6)]),
    (
        0.67,
        [(14.0, 15.0, 9.0), (8.0, 6.0, 8.0), (19.0, 17.0, 8.0)],
    ),
];

const CHIPS: [Circle; 5] = [
    (8.2, 8.4, 1.5),
    (14.6, 9.6, 1.3),
    (10.4, 14.2, 1.6),
    (16.2, 15.2, 1.4),
    (6.6, 13.0, 1.0),
];

const DOUGH: u32 = 0xd29a5c;
const CRUST: u32 = 0xa96f35;
const CHOCOLATE: u32 = 0x5b3217;

/// The crust, the dough and the chips that are left after a number of bites.
fn cookie(bites: usize) -> &'static [Runs; 3] {
    static COOKIES: OnceLock<[[Runs; 3]; 4]> = OnceLock::new();
    let cookies = COOKIES.get_or_init(|| {
        [0, 1, 2, 3].map(|bites| {
            let holes: Vec<Circle> = BITES[..bites].iter().flat_map(|bite| bite.1).collect();
            let chips = CHIPS.iter().flat_map(|&chip| bitten(chip, &holes));
            [
                bitten((12.0, 12.0, 10.7), &holes),
                bitten((12.0, 12.0, 9.3), &holes),
                chips.collect(),
            ]
        })
    });
    &cookies[bites]
}

/// What is left of `disc` without the `holes`: the arcs of the disc outside
/// every hole and of each hole inside the disc, joined end to end.
fn bitten(disc: Circle, holes: &[Circle]) -> Runs {
    const STEP: f32 = TAU / 64.0;
    let within = |p: V2, c: Circle| (p.0 - c.0).hypot(p.1 - c.1) < c.2;
    let on = |c: Circle, a: f32| (c.0 + c.2 * a.cos(), c.1 + c.2 * a.sin());

    let mut circles = vec![disc];
    circles.extend(holes);
    let mut arcs: Vec<Vec<V2>> = Vec::new();
    let mut runs = Runs::new();
    for (i, &circle) in circles.iter().enumerate() {
        let mut cuts: Vec<f32> = Vec::new();
        for (j, &other) in circles.iter().enumerate() {
            let (dx, dy) = (other.0 - circle.0, other.1 - circle.1);
            let apart = dx.hypot(dy);
            if i == j || apart >= circle.2 + other.2 || apart <= (circle.2 - other.2).abs() {
                continue;
            }
            let cos = (apart * apart + circle.2 * circle.2 - other.2 * other.2)
                / (2.0 * apart * circle.2);
            let (toward, spread) = (dy.atan2(dx), cos.clamp(-1.0, 1.0).acos());
            cuts.extend([toward - spread, toward + spread].map(|a| a.rem_euclid(TAU)));
        }
        let kept = |p: V2| {
            (i == 0 || within(p, disc))
                && !holes
                    .iter()
                    .enumerate()
                    .any(|(j, &hole)| j + 1 != i && within(p, hole))
        };
        cuts.sort_by(f32::total_cmp);
        let whole = cuts.is_empty();
        if whole {
            cuts.push(0.0);
        }
        for k in 0..cuts.len() {
            let from = cuts[k];
            let to = cuts.get(k + 1).copied().unwrap_or(cuts[0] + TAU);
            if !kept(on(circle, (from + to) / 2.0)) {
                continue;
            }
            let steps = ((to - from) / STEP).ceil().max(1.0) as usize;
            let mut arc: Vec<V2> = (0..=steps)
                .map(|s| on(circle, from + (to - from) * s as f32 / steps as f32))
                .collect();
            // Holes run the other way, which is what cuts them out.
            if i > 0 {
                arc.reverse();
            }
            if whole {
                runs.push((arc, true));
            } else {
                arcs.push(arc);
            }
        }
    }

    while let Some(mut run) = arcs.pop() {
        let gap = |a: V2, b: V2| (a.0 - b.0).hypot(a.1 - b.1);
        while gap(run[0], run[run.len() - 1]) > 0.01 {
            let end = run[run.len() - 1];
            let Some(next) = arcs.iter().position(|arc| gap(arc[0], end) < 0.01) else {
                break;
            };
            run.extend(arcs.swap_remove(next).into_iter().skip(1));
        }
        runs.push((run, true));
    }
    runs
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Eating,
    Watching,
}

struct CookieState {
    phase: Phase,
    since: Option<Instant>,
    motion: PressMotion,
    hovered: bool,
    keyboard: bool,
    focus: FocusHandle,
    /// The cookie leans over while the pointer is on the button.
    lean: Glide,
    labels: [Glide; 2],
    task: Option<Task<()>>,
    reset_after: Option<Duration>,
}

impl Pressable for CookieState {
    fn set_hovered(&mut self, hovered: bool) -> bool {
        self.hovered = hovered;
        self.motion.set_hovered(hovered)
    }
    fn press(&mut self, keyboard: bool, _: &mut Window, _: &mut App) -> bool {
        self.keyboard = keyboard;
        self.motion.press()
    }
    fn release(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.motion.release()
    }
}

impl CookieState {
    fn enter(&mut self, phase: Phase, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.phase = phase;
        self.since = Some(now);
        let watching = phase == Phase::Watching;
        for (label, shown) in self.labels.iter_mut().zip([!watching, watching]) {
            label.head_for(shown as u8 as f32, now, 0.0, Curve::Ease(0.18, OUT));
        }
        let next = match phase {
            Phase::Idle => None,
            Phase::Eating => Some((EATING, Phase::Watching)),
            Phase::Watching => self.reset_after.map(|after| (after, Phase::Idle)),
        };
        self.task = next.map(|(after, next)| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |s, cx| s.enter(next, cx)).ok();
            })
        });
        cx.notify();
    }
}

impl RenderOnce for CookieButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<CookieState>| {
                CookieState {
                    phase: Phase::Idle,
                    since: None,
                    motion: PressMotion::new(),
                    hovered: false,
                    keyboard: false,
                    focus: cx.focus_handle().tab_stop(true),
                    lean: Glide::new(0.0),
                    labels: [Glide::new(1.0), Glide::new(0.0)],
                    task: None,
                    reset_after: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        // Dark graded surface on light pages, light on dark ones.
        let light = page_is_dark(window, cx);
        let font = font(FontWeight::MEDIUM, false, window);
        let labels =
            [self.label.clone(), self.accepted_label.clone()].map(|s| text(s, &font, window));
        // Both labels share one cell, so the width never changes.
        let widest = labels.iter().map(|l| l.width.as_f32()).fold(0.0, f32::max);
        let width = PAD_LEFT + ICON + GAP + widest + PAD_RIGHT;

        let s = state.read(cx);
        let ring = focus_ring(&s.focus, s.keyboard, disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.reset_after = self.reset_after;
            s.motion.set_light(light);
            let leaning = s.phase == Phase::Idle && s.hovered && !disabled;
            s.lean.head_for(
                if leaning { -20.0 } else { 0.0 },
                now,
                0.0,
                Curve::Ease(0.3, Easing::SPRINGY),
            );
            let t = since(s.since, now);
            let face = Face {
                width,
                labels,
                shown: s.labels.map(|label| label.value(now)),
                phase: s.phase,
                t,
                lean: s.lean.value(now),
                surface: s.motion.frame(now),
                focus: ring,
            };
            let animating = match s.phase {
                Phase::Idle => false,
                Phase::Eating => true,
                Phase::Watching => t < LOOKED,
            } || face.surface.animating
                || s.lean.is_animating(now)
                || s.labels.iter().any(|label| label.is_animating(now));
            (face, s.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let phase = face.phase;
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(if phase == Phase::Watching {
            self.accepted_label
        } else {
            self.label
        });
        let button = wire(button, &state, &focus, disabled)
            .when(!disabled && phase != Phase::Idle, |el| el.cursor_default());
        if disabled {
            return button;
        }
        let (on_click, on_accept) = (self.on_click, self.on_accept);
        button.on_click(move |event, window, cx| {
            // One cookie, one consent.
            if state.read(cx).phase != Phase::Idle {
                return;
            }
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            if let Some(handler) = &on_accept {
                handler(window, cx);
            }
            state.update(cx, |s, cx| s.enter(Phase::Eating, cx));
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    labels: [ShapedLine; 2],
    shown: [f32; 2],
    phase: Phase,
    /// Seconds since the phase began.
    t: f32,
    lean: f32,
    surface: PressFrame,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let middle = HEIGHT / 2.0;
        let page = Affine::translate(origin.0, origin.1);
        let scale = self.surface.scale;
        let at = page.then(Affine::scale(scale, scale).about((self.width / 2.0, middle)));
        if let Some(focus) = self.focus {
            focus.paint(self.width, CORNER, at, window);
        }
        paint_graded_surface(
            page.bounds((0.0, 0.0), (self.width, HEIGHT)),
            self.surface,
            px(CORNER),
            window,
        );

        let ink = self.surface.text();
        for (i, (label, shown)) in self.labels.iter().zip(self.shown).enumerate() {
            let y = [-6.0, 6.0][i] * (1.0 - shown);
            // Centred, like the text of any `<button>`.
            let cell = self.width - PAD_LEFT - ICON - GAP - PAD_RIGHT;
            let left = PAD_LEFT + ICON + GAP + (cell - label.width.as_f32()) / 2.0;
            let at_text = (left, middle + y);
            paint_text(label, at_text, ink.opacity(shown), at, window);
        }

        let center = (PAD_LEFT + ICON / 2.0, middle);
        let at = at.then(Affine::rotate(self.lean).about(center));
        let grid = at.then(Affine::icon((PAD_LEFT, middle - ICON / 2.0), ICON, 24.0));
        match self.phase {
            Phase::Idle => self.paint_cookie(0, grid, window),
            Phase::Eating => {
                let bites = BITES.iter().filter(|bite| self.t >= bite.0).count();
                let (turn, scale) = chew(self.t);
                let pose = Affine::rotate(turn).then(Affine::scale(scale, scale));
                self.paint_cookie(bites, grid.then(pose.about((12.0, 12.0))), window);
                self.paint_crumbs(center, at, window);
            }
            Phase::Watching => self.paint_eye(grid, ink, window),
        }
    }

    fn color(&self, hex: u32, opacity: f32) -> Hsla {
        // The button's `brightness()` covers what is on it too.
        crate::surface::brighten(rgb_a(hex, opacity), self.surface.brightness)
    }

    fn paint_cookie(&self, bites: usize, at: Affine, window: &mut Window) {
        for (runs, color) in cookie(bites).iter().zip([CRUST, DOUGH, CHOCOLATE]) {
            fill_icon(runs, at, self.color(color, 1.0), window);
        }
    }

    fn paint_crumbs(&self, center: V2, at: Affine, window: &mut Window) {
        for (bite, (start, _)) in BITES.iter().enumerate() {
            for i in 0..4 {
                let t = self.t - start;
                if !(0.0..0.6).contains(&t) {
                    continue;
                }
                let crumb = crumb(t, bite, i);
                let (size, color) = if i > 1 {
                    (3.0, CHOCOLATE)
                } else {
                    (4.0, DOUGH)
                };
                let half = size / 2.0;
                let at = at
                    .then(Affine::translate(center.0 + crumb.x, center.1 + crumb.y))
                    .then(Affine::rotate(crumb.turn).about((half, half)));
                let outline = rounded_outline(size, size, 1.0);
                let outline = outline.into_iter().map(|p| at.apply(p)).collect();
                fill_polygons([outline], self.color(color, crumb.opacity), window);
            }
        }
    }

    /// The thing that was behind the cookie all along.
    fn paint_eye(&self, at: Affine, ink: Hsla, window: &mut Window) {
        static LIDS: OnceLock<Runs> = OnceLock::new();
        // The stroke as an outline, so it gets thinner when the eye is squeezed shut.
        let lids = LIDS.get_or_init(|| {
            let eye = svg(
                "M2 12c2.3-4.4 5.7-6.6 10-6.6s7.7 2.2 10 6.6c-2.3 4.4-5.7 6.6-10 6.6S4.3 16.4 2 12Z",
            );
            let mut ring = grown(&eye, 0.95);
            ring.extend(grown(&eye, -0.95).into_iter().map(|(mut run, closed)| {
                run.reverse();
                (run, closed)
            }));
            ring
        });
        let (open, look) = watch(self.t);
        if open <= 0.01 {
            return;
        }
        let squeezed = at.then(Affine::scale(1.0, open).about((12.0, 12.0)));
        fill_icon(lids, squeezed, ink, window);
        let pupil = squeezed.then(Affine::translate(12.0 + look - 3.1, 12.0 - 3.1));
        let circle = rounded_outline(6.2, 6.2, 3.1);
        let circle = circle.into_iter().map(|p| pupil.apply(p)).collect();
        fill_polygons([circle], self.color(0xef4444, 1.0), window);
    }
}

/// Turn and size of the cookie as it is bitten, `t` seconds in.
fn chew(t: f32) -> V2 {
    let times = [0.0, 0.07, 0.2, 0.36, 0.43, 0.56, 0.72, 0.8, 1.0];
    let turns = [0.0, -16.0, 0.0, 0.0, 18.0, 0.0, 0.0, -12.0, 0.0];
    let sizes = [1.0, 0.88, 1.0, 1.0, 0.88, 1.0, 1.0, 0.8, 0.8];
    let keys = |values: [f32; 9]| {
        let keys = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|i| (times[i], values[i], IN_OUT));
        frames(t, 0.0, 0.84, &keys)
    };
    (keys(turns), keys(sizes))
}

struct Crumb {
    x: f32,
    y: f32,
    turn: f32,
    opacity: f32,
}

/// Crumb `i` of a bite, `t` seconds after it.
fn crumb(t: f32, bite: usize, i: usize) -> Crumb {
    let side = if i % 2 == 1 { 1.0 } else { -1.0 };
    let i = i as f32;
    let keys = |up: f32, down: f32| {
        let keys = [(0.0, 0.0, OUT), (0.3, up, EASE_IN), (1.0, down, EASE_IN)];
        frames(t, 0.0, 0.6, &keys)
    };
    Crumb {
        x: side * keys(5.0 + i * 2.0, 9.0 + i * 3.0),
        y: keys(-8.0 - i, 26.0 + bite as f32 * 3.0),
        turn: side * 220.0 * OUT.apply(t / 0.6),
        opacity: keys(1.0, 0.0),
    }
}

/// How far the eye is open and where it looks, `t` seconds after it appeared.
fn watch(t: f32) -> V2 {
    let lids = [
        (0.0, 0.0, IN_OUT),
        (0.12, 1.0, IN_OUT),
        (0.84, 1.0, IN_OUT),
        (0.92, 0.1, IN_OUT),
        (1.0, 1.0, IN_OUT),
    ];
    let look = [
        (0.0, 0.0, IN_OUT),
        (0.15, 4.0, IN_OUT),
        (0.4, 4.0, IN_OUT),
        (0.55, -4.0, IN_OUT),
        (0.85, -4.0, IN_OUT),
        (1.0, 0.0, IN_OUT),
    ];
    (frames(t, 0.0, 1.7, &lids), frames(t, 0.25, 1.5, &look))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(runs: &Runs) -> f32 {
        let twice = |run: &Vec<V2>| -> f32 {
            let next = run.iter().cycle().skip(1);
            run.iter()
                .zip(next)
                .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
                .sum()
        };
        runs.iter().map(|(run, _)| twice(run) / 2.0).sum()
    }

    #[test]
    fn a_whole_disc_has_nothing_missing() {
        let whole = area(&bitten((12.0, 12.0, 10.0), &[]));
        assert!((whole - std::f32::consts::PI * 100.0).abs() < 1.5);
    }

    #[test]
    fn overlapping_holes_are_cut_out_once() {
        let disc = (0.0, 0.0, 10.0);
        // Compared with a grid of points, including one hole fully inside.
        let holes = [(9.0, 0.0, 4.0), (9.0, 4.0, 4.0), (-3.0, 0.0, 2.0)];
        let inside = |p: V2, c: Circle| (p.0 - c.0).hypot(p.1 - c.1) < c.2;
        let mut counted = 0.0;
        for i in 0..400 {
            for j in 0..400 {
                let p = (i as f32 * 0.05 - 9.975, j as f32 * 0.05 - 9.975);
                if inside(p, disc) && !holes.iter().any(|&hole| inside(p, hole)) {
                    counted += 0.0025;
                }
            }
        }
        assert!((area(&bitten(disc, &holes)) - counted).abs() < 2.0);
    }

    #[test]
    fn every_bite_leaves_less() {
        let left = [0, 1, 2, 3].map(|bites| area(&cookie(bites)[0]));
        assert!(left.windows(2).all(|pair| pair[1] < pair[0]));
        assert!(left[3] < left[0] * 0.2);
    }

    #[test]
    fn the_eye_looks_both_ways_and_blinks() {
        assert_eq!(watch(0.0).0, 0.0);
        assert!(watch(0.25 + 1.5 * 0.3).1 > 3.9);
        assert!(watch(0.25 + 1.5 * 0.7).1 < -3.9);
        assert!(watch(1.7 * 0.92).0 < 0.11);
        assert_eq!(watch(LOOKED), (1.0, 0.0));
    }
}
