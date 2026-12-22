//! VoodooButton: a stitched doll of a button. Pins stay where you click, it
//! flinches from each one, and the last pin sets off the curse.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Styled, Task, Window, linear_color_stop,
    linear_gradient, prelude::FluentBuilder,
};
use std::{cell::Cell, rc::Rc};

use crate::interaction::{ClickHandler, wire};
use crate::letters::paint_letters;
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, Fade, FocusRing, Glide, HEIGHT, Press, Pressed, Runs, V2, fill_disc,
    fill_rounded, font, paint_turned_face, painted_button, since, text,
};
use crate::star_thief::{EASE_IN, frames, rounded_outline, tween};
use crate::surface::{PressFrame, ms, page_is_dark, paint_graded_surface, rgb_a};
use crate::tamper_seal::stroke_runs;

type PinHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type CurseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A doll of a button. The real action is the last pin's.
///
/// ```ignore
/// VoodooButton::new("doll").on_curse(|_, _| println!("cursed"))
/// ```
#[derive(IntoElement)]
pub struct VoodooButton {
    id: ElementId,
    labels: Vec<SharedString>,
    cursed_label: SharedString,
    reset_after: Duration,
    disabled: bool,
    on_pin: Option<PinHandler>,
    on_curse: Option<CurseHandler>,
    on_click: Option<ClickHandler>,
}

impl VoodooButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            labels: ["Stick a pin in it", "Ow.", "Please stop."]
                .map(SharedString::from)
                .into(),
            cursed_label: "Cursed".into(),
            reset_after: Duration::from_millis(1800),
            disabled: false,
            on_pin: None,
            on_curse: None,
            on_click: None,
        }
    }

    /// One label per pin. The last pin fires `on_curse`.
    pub fn labels(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Label once the curse is on.
    pub fn cursed_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cursed_label = label.into();
        self
    }

    /// How long before the pins fall out.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = reset_after;
        self
    }

    /// Fired with the number of pins after each one that isn't the last.
    pub fn on_pin(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_pin = Some(Rc::new(handler));
        self
    }

    /// Fired by the last pin.
    pub fn on_curse(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_curse = Some(Rc::new(handler));
        self
    }

    /// Fired for every pin, first. Call `window.prevent_default()` to stop it.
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

const PAD: f32 = 16.0;
const CORNER: f32 = 10.0;
const MIDDLE: f32 = HEIGHT / 2.0;

const OUT: Easing = Easing::EASE_OUT;
const IN_OUT: Easing = Easing::EASE_IN_OUT;

/// Where pins go when they come from the keyboard, as parts of the button's size.
const SPOTS: [V2; 5] = [
    (0.24, 0.42),
    (0.74, 0.5),
    (0.5, 0.34),
    (0.12, 0.6),
    (0.88, 0.4),
];
const FLINCH: f32 = 0.42;
const FALL: f32 = 0.5;

#[derive(Clone, Copy)]
struct Pin {
    /// Parts of the button's size.
    x: f32,
    y: f32,
    stuck: Instant,
}

struct VoodooState {
    pins: Vec<Pin>,
    /// The pins of the last curse, on their way down.
    fallen: Vec<Pin>,
    fell: Option<Instant>,
    cursed: Option<Instant>,
    flinched: Option<Instant>,
    /// Which way it jerks, and how hard.
    flinch: V2,
    press: Press,
    blood: Glide,
    stitches: Option<Fade>,
    /// Opacity of each label. They also rise as they appear.
    labels: Vec<Glide>,
    reset_after: Duration,
    /// Where the button was painted last.
    corner: Rc<Cell<V2>>,
    task: Option<Task<()>>,
}

impl Pressed for VoodooState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl VoodooState {
    /// Sticks a pin in. Returns how many there are, unless it is cursed already.
    fn stick(&mut self, (x, y): V2, needed: usize, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.flinched = Some(now);
        self.flinch = ((0.5 - x) * 2.0, 1.0 + self.pins.len() as f32 * 0.35);
        self.pins.push(Pin { x, y, stuck: now });
        if self.pins.len() >= needed {
            self.cursed = Some(now);
            let after = self.reset_after;
            self.blood
                .head_for(1.0, now, 0.08, Curve::Ease(0.12, IN_OUT));
            self.task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |s, cx| s.let_go(cx)).ok();
            }));
        }
        cx.notify();
    }

    fn let_go(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.fallen = std::mem::take(&mut self.pins);
        self.fell = Some(now);
        self.blood.head_for(0.0, now, 0.0, Curve::Ease(0.5, IN_OUT));
        cx.notify();
    }

    fn is_cursed(&self) -> bool {
        self.cursed.is_some() && self.fell < self.cursed
    }
}

impl RenderOnce for VoodooButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<VoodooState>| {
                VoodooState {
                    pins: Vec::new(),
                    fallen: Vec::new(),
                    fell: None,
                    cursed: None,
                    flinched: None,
                    flinch: (0.0, 0.0),
                    press: Press::new(
                        1.0,
                        (Duration::ZERO, Easing::Linear),
                        (Duration::ZERO, Easing::Linear),
                        cx,
                    ),
                    blood: Glide::new(0.0),
                    stitches: None,
                    labels: Vec::new(),
                    reset_after: self.reset_after,
                    corner: Rc::default(),
                    task: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let needed = self.labels.len().max(1);
        // Dark graded surface on light pages, light on dark ones.
        let light = page_is_dark(window, cx);
        let surface = PressFrame {
            scale: 1.0,
            brightness: 1.0,
            light,
            animating: false,
        };
        let font = font(FontWeight::MEDIUM, false, window);
        let texts: Vec<_> = self.labels.iter().chain([&self.cursed_label]).collect();
        let lines: Vec<_> = texts
            .iter()
            .map(|&s| text(s.clone(), &font, window))
            .collect();
        // Every label shares one cell, so the width never changes.
        let widest = lines.iter().map(|l| l.width.as_f32()).fold(0.0, f32::max);
        let width = PAD * 2.0 + widest;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, label, cursed, animating) = state.update(cx, |s, _| {
            s.reset_after = self.reset_after;
            let cursed = s.is_cursed();
            let label = if cursed {
                lines.len() - 1
            } else {
                s.pins.len().min(lines.len() - 1)
            };
            let first = s.labels.is_empty();
            s.labels.resize(lines.len(), Glide::new(0.0));
            for (i, glide) in s.labels.iter_mut().enumerate() {
                let shown = (i == label) as u8 as f32;
                if first {
                    *glide = Glide::new(shown);
                }
                let duration = if i == label { 0.16 } else { 0.08 };
                glide.head_for(shown, now, 0.0, Curve::Ease(duration, OUT));
            }
            let thread = if cursed {
                rgb_a(0xffffff, 0.45)
            } else {
                rgb_a(surface.ink(), 0.3)
            };
            let stitches = s.stitches.get_or_insert(Fade::new(thread));
            stitches.set(thread, now, ms(300), Easing::STANDARD);

            let fall = since(s.fell, now);
            if fall >= FALL {
                s.fallen.clear();
            }
            let curse = cursed.then(|| since(s.cursed, now));
            let mut pins: Vec<_> = s.fallen.iter().map(|pin| pose(pin, None, now)).collect();
            for (pose, pin) in pins.iter_mut().zip(&s.fallen) {
                pose.fall(pin, fall);
            }
            pins.extend(s.pins.iter().map(|pin| pose(pin, curse, now)));
            let flinch = since(s.flinched, now);
            let face = Face {
                width,
                shown: s.labels.iter().map(|label| label.value(now)).collect(),
                lines,
                surface,
                blood: s.blood.value(now),
                thread: stitches.value(now),
                flinch: jerk(flinch, s.flinch),
                pins,
                focus: ring,
                corner: s.corner.clone(),
            };
            let shaking = |pin: &Pin| since(Some(pin.stuck), now) < 0.6;
            let animating = flinch < FLINCH
                || !s.fallen.is_empty()
                || s.pins.iter().any(shaking)
                || curse.is_some_and(|t| t < 0.5)
                || s.blood.is_animating(now)
                || stitches.is_animating(now)
                || s.labels.iter().any(|label| label.is_animating(now));
            (face, s.press.focus.clone(), label, cursed, animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let name = texts[label].clone();
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(name);
        let button = wire(button, &state, &focus, disabled).when(!disabled, |el| {
            if cursed {
                el.cursor_default()
            } else {
                el.cursor_crosshair()
            }
        });
        if disabled {
            return button;
        }
        let (on_click, on_pin, on_curse) = (self.on_click, self.on_pin, self.on_curse);
        button.on_click(move |event, window, cx| {
            if state.read(cx).is_cursed() {
                return;
            }
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            let s = state.read(cx);
            let (pins, corner) = (s.pins.len() + 1, s.corner.get());
            // Keyboard clicks have no position, so those pins get one picked for them.
            let at = match event {
                ClickEvent::Keyboard(_) => SPOTS[(pins - 1) % SPOTS.len()],
                _ => {
                    let p = event.position();
                    (
                        (p.x.as_f32() - corner.0) / width,
                        (p.y.as_f32() - corner.1) / HEIGHT,
                    )
                }
            };
            state.update(cx, |s, cx| s.stick(at, needed, cx));
            if pins >= needed {
                if let Some(handler) = &on_curse {
                    handler(window, cx);
                }
            } else if let Some(handler) = &on_pin {
                handler(pins, window, cx);
            }
        })
    }
}

/// Where a pin is: its point as parts of the button, and how it has moved since.
struct Pose {
    point: V2,
    moved: V2,
    drop: f32,
    lean: f32,
    opacity: f32,
}

/// A pin that is stuck in. `curse` is the time since the curse, if there is one.
fn pose(pin: &Pin, curse: Option<f32>, now: Instant) -> Pose {
    let t = since(Some(pin.stuck), now);
    let lean = (pin.x - 0.5) * 60.0;
    let wobble = |t: f32, duration: f32, swings: &[f32]| {
        let last = swings.len() as f32 + 1.0;
        let mut keys = vec![(0.0, 0.0, OUT)];
        keys.extend((1..).zip(swings).map(|(i, &by)| (i as f32 / last, by, OUT)));
        keys.push((1.0, 0.0, OUT));
        lean + frames(t, 0.08, duration, &keys)
    };
    let arrived = EASE_IN.apply(t / 0.1);
    Pose {
        point: (pin.x, pin.y),
        moved: (0.0, 0.0),
        drop: -18.0 * (1.0 - arrived),
        lean: match curse {
            Some(t) => wobble(t, 0.4, &[7.0, -7.0, 5.0, -5.0]),
            None => wobble(t, 0.5, &[14.0, -9.0, 4.0]),
        },
        opacity: arrived,
    }
}

impl Pose {
    fn fall(&mut self, pin: &Pin, t: f32) {
        let t = tween(t, 0.0, FALL, 0.0, 1.0, EASE_IN);
        self.moved = ((pin.x - 0.5) * 24.0 * t, 46.0 * t);
        self.opacity *= 1.0 - t;
    }
}

/// How it jerks away from a pin: movement and turn, `t` seconds after it.
fn jerk(t: f32, (away, strength): V2) -> (f32, f32, f32) {
    let keys = |out: f32, back: f32| {
        let keys = [
            (0.0, 0.0, IN_OUT),
            (0.18, out, IN_OUT),
            (0.5, back, IN_OUT),
            (1.0, 0.0, IN_OUT),
        ];
        frames(t, 0.0, FLINCH, &keys)
    };
    (
        keys(away * 7.0 * strength, away * -2.5),
        keys(3.0 * strength, -1.5),
        keys(away * -4.0 * strength, away * 2.0),
    )
}

/// One frame of the button.
struct Face {
    width: f32,
    lines: Vec<ShapedLine>,
    shown: Vec<f32>,
    surface: PressFrame,
    blood: f32,
    thread: gpui::Hsla,
    flinch: (f32, f32, f32),
    pins: Vec<Pose>,
    focus: Option<FocusRing>,
    corner: Rc<Cell<V2>>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        self.corner.set(origin);
        let page = Affine::translate(origin.0, origin.1);
        if let Some(focus) = self.focus {
            focus.paint(self.width, CORNER, page, window);
        }
        let (x, y, turn) = self.flinch;
        let at = page
            .then(Affine::translate(x, y))
            .then(Affine::rotate(turn).about((self.width / 2.0, MIDDLE)));
        if at.is_plain() {
            let bounds = at.bounds((0.0, 0.0), (self.width, HEIGHT));
            paint_graded_surface(bounds, self.surface, gpui::px(CORNER), window);
        } else {
            paint_turned_face(self.width, CORNER, &self.surface, at, None, window);
        }
        if self.blood > 0.002 {
            let blood = linear_gradient(
                180.0 + turn,
                linear_color_stop(rgb_a(0xa3121f, self.blood), 0.0),
                linear_color_stop(rgb_a(0x6d0a14, self.blood), 1.0),
            );
            let size = (self.width, HEIGHT);
            fill_rounded((0.0, 0.0), size, CORNER, blood, at, window);
        }
        // Sewn shut, like the doll.
        let mut thread = stitches(self.width);
        for (stitch, _) in &mut thread {
            stitch.iter_mut().for_each(|p| *p = at.apply(*p));
        }
        stroke_runs(window, &thread, 1.0, false, self.thread);

        for (i, (line, &shown)) in self.lines.iter().zip(&self.shown).enumerate() {
            // The curse is written in white, on blood.
            let ink = if i + 1 == self.lines.len() {
                0xffffff
            } else {
                self.surface.ink()
            };
            let from = (
                (self.width - line.width.as_f32()) / 2.0,
                MIDDLE + 5.0 * (1.0 - shown),
            );
            paint_letters(line, from, rgb_a(ink, shown), at, None, window);
        }
        for pin in &self.pins {
            let to = (pin.point.0 * self.width, pin.point.1 * HEIGHT);
            let at = at
                .then(Affine::translate(to.0 + pin.moved.0, to.1 + pin.moved.1))
                .then(Affine::translate(0.0, pin.drop))
                .then(Affine::rotate(pin.lean));
            paint_pin(pin.opacity, at, window);
        }
    }
}

/// A pin with its point at the origin, head up.
fn paint_pin(opacity: f32, at: Affine, window: &mut Window) {
    let color = |hex: u32, a: f32| rgb_a(hex, a * opacity);
    let needle = |width: f32, hex: u32, window: &mut Window| {
        let from = (-width / 2.0, -21.0);
        fill_rounded(from, (width, 21.0), 0.0, color(hex, 1.0), at, window);
    };
    needle(2.6, 0x171717, window);
    needle(1.2, 0xd4d4d8, window);
    fill_disc((0.0, -23.0), 4.7, color(0x7f0d18, 1.0), at, window);
    fill_disc((0.0, -23.0), 3.7, color(0xe11d2e, 1.0), at, window);
    fill_disc((-1.3, -24.3), 1.1, color(0xffffff, 0.75), at, window);
}

/// The dashes of a 1px dashed border, 3px inside the edge.
fn stitches(width: f32) -> Runs {
    const DASH: f32 = 3.0;
    const GAP: f32 = 2.0;
    let inset = 3.5;
    let mut outline: Vec<V2> = rounded_outline(width - inset * 2.0, HEIGHT - inset * 2.0, 6.5)
        .into_iter()
        .map(|p| (p.0 + inset, p.1 + inset))
        .collect();
    outline.push(outline[0]);
    let length: f32 = outline
        .windows(2)
        .map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1))
        .sum();
    // A whole number of stitches, so the thread meets itself.
    let count = (length / (DASH + GAP)).round().max(1.0);
    let period = length / count;
    let dash = period * DASH / (DASH + GAP);

    let mut runs = Runs::new();
    let mut run = vec![outline[0]];
    let (mut walked, mut turn, mut sewing) = (0.0, dash, true);
    for pair in outline.windows(2) {
        let (dx, dy) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
        let step = dx.hypot(dy);
        while turn <= walked + step + 1e-3 && step > 0.0 {
            let share = ((turn - walked) / step).min(1.0);
            let p = (pair[0].0 + dx * share, pair[0].1 + dy * share);
            if sewing {
                run.push(p);
                runs.push((std::mem::take(&mut run), false));
                turn += period - dash;
            } else {
                run = vec![p];
                turn += dash;
            }
            sewing = !sewing;
        }
        if sewing {
            run.push(pair[1]);
        }
        walked += step;
    }
    runs.retain(|(run, _)| run.len() > 1);
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stitches_are_even_and_go_all_the_way_round() {
        let runs = stitches(128.7);
        let length = |run: &Vec<V2>| -> f32 {
            run.windows(2)
                .map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1))
                .sum()
        };
        assert!(runs.iter().all(|(run, _)| (length(run) - 3.0).abs() < 0.2));
        let around = 2.0 * (121.7 + 29.0) - 8.0 * 6.5 + std::f32::consts::TAU * 6.5;
        assert_eq!(runs.len(), (around / 5.0).round() as usize);
    }

    #[test]
    fn it_jerks_away_from_the_pin_and_settles() {
        // Stuck on the right, it moves left and tips.
        let (x, y, turn) = jerk(FLINCH * 0.18, (-0.8, 1.35));
        assert!((x + 0.8 * 7.0 * 1.35).abs() < 1e-3 && y > 4.0 && turn > 4.0);
        assert_eq!(jerk(FLINCH, (-0.8, 1.35)), (0.0, 0.0, 0.0));
        assert_eq!(jerk(f32::MAX, (-0.8, 1.35)), (0.0, 0.0, 0.0));
    }

    #[test]
    fn a_pin_lands_wobbles_and_leans_outwards() {
        let now = Instant::now();
        let pin = Pin {
            x: 0.8,
            y: 0.5,
            stuck: now,
        };
        let start = pose(&pin, None, now);
        assert_eq!((start.drop, start.opacity), (-18.0, 0.0));
        let end = pose(&pin, None, now + ms(700));
        assert_eq!((end.drop, end.opacity), (0.0, 1.0));
        assert!((end.lean - 18.0).abs() < 1e-3);
        let swing = pose(&pin, None, now + ms(205));
        assert!((swing.lean - 32.0).abs() < 0.1);
    }
}
