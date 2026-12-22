//! HeartButton: a like that pops with a ring and confetti dots, and cracks in
//! two when it is taken back.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, Hsla, IntoElement, RenderOnce,
    StatefulInteractiveElement, Toggled, Window, px, quad, transparent_black,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, Pressable, wire};
use crate::motion::{Easing, Instant, Transition};
use crate::social::{
    Affine, Count, Fade, FocusRing, HEIGHT, Press, RADIUS, Roller, Runs, V2, count_width,
    fill_icon, fill_polygons, font, grouped, paint_count, painted_button, since, stroke_icon, svg,
};
use crate::star_thief::{EASE_IN, frames, tween};
use crate::surface::{ms, page_is_dark, rgb_a};
use crate::tamper_seal::clip_polygon;

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A heart that pops when you like, and breaks when you take it back.
///
/// ```ignore
/// HeartButton::new("heart").count(999).on_liked_change(|liked, _, _| println!("{liked}"))
/// ```
#[derive(IntoElement)]
pub struct HeartButton {
    id: ElementId,
    count: Option<u64>,
    liked: Option<bool>,
    default_liked: bool,
    disabled: bool,
    on_liked_change: Option<ChangeHandler>,
    on_click: Option<ClickHandler>,
}

impl HeartButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            count: None,
            liked: None,
            default_liked: false,
            disabled: false,
            on_liked_change: None,
            on_click: None,
        }
    }

    /// Likes before the visitor's own. One is added while liked. Leave it out for
    /// the heart alone.
    pub fn count(mut self, count: u64) -> Self {
        self.count = Some(count);
        self
    }

    /// Whether it is liked (controlled).
    pub fn liked(mut self, liked: bool) -> Self {
        self.liked = Some(liked);
        self
    }

    /// Whether it starts out liked (uncontrolled).
    pub fn default_liked(mut self, liked: bool) -> Self {
        self.default_liked = liked;
        self
    }

    /// Fired with the next state on click.
    pub fn on_liked_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_liked_change = Some(Rc::new(handler));
        self
    }

    /// Fired before the heart changes. Call `window.prevent_default()` to stop it.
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

// heart from Lucide, ISC License.
const HEART: &str = "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5";
const PINK: u32 = 0xf91880;
const DOTS: [u32; 7] = [
    0xf91880, 0x8b5cf6, 0x22c1ee, 0xffb020, 0xf91880, 0x10b981, 0x8b5cf6,
];

/// The crack, top to bottom, on the 24-unit grid.
const CRACK: [V2; 5] = [
    (12.0, -2.4),
    (10.08, 8.16),
    (14.4, 12.48),
    (10.08, 16.8),
    (12.0, 26.4),
];

const ICON: f32 = 20.0;
const ICON_AT: V2 = ((HEIGHT - ICON) / 2.0, (HEIGHT - ICON) / 2.0);
const CENTER: V2 = (HEIGHT / 2.0, HEIGHT / 2.0);
const GAP: f32 = 2.0;
const PAD_RIGHT: f32 = 10.0;

const OUT: Easing = Easing::EASE_OUT;
const IN_OUT: Easing = Easing::EASE_IN_OUT;

/// Every animation a click starts is over by then.
const PLAY_END: f32 = 0.8;

fn heart() -> &'static Runs {
    static RUNS: OnceLock<Runs> = OnceLock::new();
    RUNS.get_or_init(|| svg(HEART))
}

/// The two pieces of the heart, left then right.
fn halves() -> &'static [Runs; 2] {
    static PIECES: OnceLock<[Runs; 2]> = OnceLock::new();
    PIECES.get_or_init(|| {
        let whole = &heart()[0].0;
        [-1.0, 1.0].map(|side| vec![(crack(whole, side), true)])
    })
}

/// Where the crack runs at height `y`.
fn crack_x(y: f32) -> f32 {
    let pair = CRACK
        .windows(2)
        .find(|pair| y <= pair[1].1)
        .unwrap_or(&CRACK[3..]);
    let (a, b) = (pair[0], pair[1]);
    a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1)
}

/// The part of `outline` on one side of the crack. Straightening the crack first
/// turns it into a plain cut.
fn crack(outline: &[V2], side: f32) -> Vec<V2> {
    // The crack only bends at its corners, so add a point wherever an edge meets one.
    let bent = |points: &[V2]| {
        let mut out = Vec::new();
        for (i, &a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            out.push(a);
            let mut stops: Vec<f32> = CRACK
                .iter()
                .map(|corner| (corner.1 - a.1) / (b.1 - a.1))
                .filter(|t| *t > 0.0 && *t < 1.0)
                .collect();
            stops.sort_by(f32::total_cmp);
            out.extend(
                stops
                    .into_iter()
                    .map(|t| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)),
            );
        }
        out
    };
    let straight: Vec<V2> = bent(outline)
        .into_iter()
        .map(|(x, y)| (x - crack_x(y), y))
        .collect();
    let cut = clip_polygon(&straight, |p| p.0 * side, None);
    bent(&cut)
        .into_iter()
        .map(|(x, y)| (x + crack_x(y), y))
        .collect()
}

struct HeartState {
    own: bool,
    shown: bool,
    changed: Option<Instant>,
    /// How much of the empty heart showed when it last changed.
    outline_from: f32,
    press: Press,
    /// The wash behind the heart.
    wash: Transition,
    color: Fade,
    count: Roller,
}

impl HeartState {
    fn show(&mut self, liked: bool, now: Instant) {
        if self.shown != liked {
            self.outline_from = self.outline(now);
            self.shown = liked;
            self.changed = Some(now);
        }
    }

    /// The empty heart. After a break it only comes back once the pieces have dropped.
    fn outline(&self, now: Instant) -> f32 {
        let (to, delay) = if self.shown { (0.0, 0.0) } else { (1.0, 0.3) };
        let t = since(self.changed, now);
        tween(t, delay, 0.16, self.outline_from, to, IN_OUT)
    }
}

impl Pressable for HeartState {
    fn set_hovered(&mut self, hovered: bool) -> bool {
        self.press.hovered = hovered;
        self.wash
            .animate_to(hovered as u8 as f32, ms(200), Easing::STANDARD)
    }
    fn press(&mut self, keyboard: bool, _: &mut Window, _: &mut App) -> bool {
        self.press.press(keyboard)
    }
    fn release(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.press.release()
    }
}

impl RenderOnce for HeartButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial = self.liked.unwrap_or(self.default_liked);
        let dark = page_is_dark(window, cx);
        let color = |lit: bool| match (lit, dark) {
            (true, true) => rgb_a(PINK, 1.0),
            (true, false) => rgb_a(0xd30f69, 1.0),
            (false, true) => rgb_a(0xa1a1a1, 1.0),
            (false, false) => rgb_a(0x525252, 1.0),
        };
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<HeartState>| {
                let ease = (ms(200), Easing::STANDARD);
                HeartState {
                    own: initial,
                    shown: initial,
                    changed: None,
                    outline_from: 0.0,
                    press: Press::new(0.9, ease, ease, cx),
                    wash: Transition::new(0.0),
                    color: Fade::new(color(initial)),
                    count: Roller::default(),
                }
            });

        let now = Instant::now();
        let (controlled, disabled) = (self.liked, self.disabled);
        let liked = controlled.unwrap_or(state.read(cx).own);
        let total = self.count.map(|n| n.saturating_add(liked as u64) as i64);
        let font = font(FontWeight::MEDIUM, true, window);
        let count_w = self.count.map_or(0.0, |n| {
            count_width([n.saturating_add(1) as i64], &font, window)
        });
        let width = match total {
            Some(_) => HEIGHT + GAP + count_w + PAD_RIGHT,
            None => HEIGHT,
        };

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.show(liked, now);
            let hovered = s.press.hovered && !disabled;
            s.color
                .set(color(liked || hovered), now, ms(200), Easing::STANDARD);
            let t = since(s.changed, now);
            let (count, rolling) = match total {
                Some(total) => s.count.frame(total, now),
                None => Default::default(),
            };
            let face = Face {
                width,
                liked,
                t,
                scale: s.press.scale(now),
                wash: if disabled { 0.0 } else { s.wash.value(now) },
                outline: s.outline(now),
                color: s.color.value(now),
                count,
                count_w,
                focus: ring,
            };
            let animating = t < PLAY_END
                || rolling
                || s.press.is_animating(now)
                || s.wash.is_animating(now)
                || s.color.is_animating(now);
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let spoken = match total {
            Some(total) => format!("Like, {} likes", grouped(total)),
            None => "Like".into(),
        };
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, &font, window);
        })
        .aria_label(spoken)
        .aria_toggled(if liked { Toggled::True } else { Toggled::False });

        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let (on_click, on_liked_change) = (self.on_click, self.on_liked_change);
        button.on_click(move |event, window, cx| {
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            let next = !controlled.unwrap_or(state.read(cx).own);
            if controlled.is_none() {
                state.update(cx, |s, cx| {
                    s.own = next;
                    cx.notify();
                });
            }
            if let Some(handler) = &on_liked_change {
                handler(next, window, cx);
            }
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    liked: bool,
    /// Seconds since it last changed.
    t: f32,
    scale: f32,
    wash: f32,
    outline: f32,
    color: Hsla,
    count: Count,
    count_w: f32,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, font: &gpui::Font, window: &mut Window) {
        let page = Affine::translate(origin.0, origin.1);
        let at = page.then(Affine::scale(self.scale, self.scale).about(CENTER));
        if let Some(focus) = self.focus {
            focus.paint(self.width, RADIUS, page, window);
        }
        if self.wash > 0.0 {
            window.paint_quad(quad(
                at.bounds((0.0, 0.0), (HEIGHT, HEIGHT)),
                px(RADIUS * self.scale),
                rgb_a(PINK, 0.12 * self.wash),
                px(0.0),
                transparent_black(),
                Default::default(),
            ));
        }

        let grid = Affine::icon(ICON_AT, ICON, 24.0);
        let sized = |scale: f32| {
            at.then(Affine::scale(scale, scale).about(CENTER))
                .then(grid)
        };
        stroke_icon(
            heart(),
            sized(0.4 + 0.6 * self.outline),
            1.9,
            self.color.opacity(self.outline),
            window,
        );

        let pink = rgb_a(PINK, 1.0);
        if self.liked {
            if self.t >= 0.14 {
                let keys = [
                    (0.0, 0.0, IN_OUT),
                    (0.35, 1.32, IN_OUT),
                    (0.6, 0.88, IN_OUT),
                    (0.8, 1.06, IN_OUT),
                    (1.0, 1.0, IN_OUT),
                ];
                fill_icon(
                    heart(),
                    sized(frames(self.t, 0.14, 0.55, &keys)),
                    pink,
                    window,
                );
            }
            self.paint_burst(at, window);
        } else if self.t < PLAY_END {
            self.paint_pieces(at.then(grid), pink, window);
        }

        paint_count(
            &self.count,
            font,
            (HEIGHT + GAP, HEIGHT / 2.0),
            self.count_w,
            self.color,
            page,
            window,
        );
    }

    /// A ring that thins out as it grows, then dots in every direction.
    fn paint_burst(&self, at: Affine, window: &mut Window) {
        if self.t < 0.38 {
            let grown = OUT.apply(self.t / 0.38);
            let radius = RADIUS * grown;
            let border = 18.0 * (1.0 - grown) * grown;
            window.paint_quad(quad(
                at.bounds(
                    (CENTER.0 - radius, CENTER.1 - radius),
                    (radius * 2.0, radius * 2.0),
                ),
                px(radius * at.factor()),
                transparent_black(),
                px(border * at.factor()),
                rgb_a(PINK, 0.9 - 0.5 * grown),
                Default::default(),
            ));
        }
        if !(0.16..PLAY_END).contains(&self.t) {
            return;
        }
        let keys = |a, b, c| {
            let keys = [(0.0, a, OUT), (0.5, b, OUT), (1.0, c, OUT)];
            frames(self.t, 0.16, 0.6, &keys)
        };
        let size = keys(0.0, 1.0, 0.0);
        for i in 0..DOTS.len() {
            let ray = at
                .then(Affine::translate(CENTER.0, CENTER.1))
                .then(Affine::rotate(-90.0 + i as f32 * 360.0 / 7.0));
            // A big dot on the ray, and a small one beside it.
            let dots = [
                (keys(8.0, 19.0, 24.0) + 2.0, 0.0, 2.0, DOTS[i]),
                (keys(8.0, 16.0, 19.0) + 1.5, 5.5, 1.5, DOTS[(i + 3) % 7]),
            ];
            for (x, y, radius, color) in dots {
                let (cx, cy) = ray.apply((x, y));
                let r = radius * size * at.factor();
                if r > 0.05 {
                    window.paint_quad(quad(
                        gpui::Bounds::centered_at(
                            gpui::point(px(cx), px(cy)),
                            gpui::size(px(r * 2.0), px(r * 2.0)),
                        ),
                        px(r),
                        rgb_a(color, 1.0),
                        px(0.0),
                        transparent_black(),
                        Default::default(),
                    ));
                }
            }
        }
    }

    /// Taking a like back breaks it: the halves lean apart, then drop.
    fn paint_pieces(&self, grid: Affine, pink: Hsla, window: &mut Window) {
        let keys = |values: [f32; 4]| {
            let easings = [OUT, Easing::Linear, EASE_IN, EASE_IN];
            let keys = [0, 1, 2, 3].map(|i| ([0.0, 0.16, 0.36, 1.0][i], values[i], easings[i]));
            frames(self.t, 0.0, 0.7, &keys)
        };
        let opacity = keys([1.0, 1.0, 1.0, 0.0]);
        if opacity <= 0.002 {
            return;
        }
        for (piece, side) in halves().iter().zip([-1.0, 1.0]) {
            // The moves are in pixels, the grid is 24 units over 20 of them.
            let unit = 24.0 / ICON;
            let fall = Affine::translate(
                side * keys([0.0, 1.5, 2.0, 9.0]) * unit,
                keys([0.0, 0.0, 0.0, 20.0]) * unit,
            )
            .then(Affine::rotate(side * keys([0.0, 10.0, 12.0, 58.0])));
            let at = grid.then(fall.about((12.0, 24.0)));
            fill_polygons(
                piece
                    .iter()
                    .map(|(run, _)| run.iter().map(|&p| at.apply(p)).collect()),
                pink.opacity(opacity),
                window,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(points: &[V2]) -> f32 {
        let twice: f32 = points
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let b = points[(i + 1) % points.len()];
                a.0 * b.1 - b.0 * a.1
            })
            .sum();
        (twice / 2.0).abs()
    }

    #[test]
    fn the_halves_add_up_to_the_heart() {
        let [left, right] = halves();
        let whole = area(&heart()[0].0);
        let split = area(&left[0].0) + area(&right[0].0);
        assert!((whole - split).abs() < 0.05, "{whole} vs {split}");
        assert!(left[0].0.iter().all(|p| p.0 <= crack_x(p.1) + 1e-3));
        assert!(right[0].0.iter().all(|p| p.0 >= crack_x(p.1) - 1e-3));
    }
}
