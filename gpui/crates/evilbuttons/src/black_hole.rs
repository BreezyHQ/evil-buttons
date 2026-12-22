//! BlackHoleButton: a button with a black hole for an icon. It swallows the label
//! letter by letter, then the button itself.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Styled, Task, Window, prelude::FluentBuilder, px,
};
use std::{f32::consts::TAU, rc::Rc};

use crate::interaction::{ClickHandler, wire};
use crate::letters::{paint_letters, spread};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, FocusRing, Glide, HEIGHT, Press, Pressed, V2, fill_disc, fill_polygons, font,
    mix, paint_turned_face, painted_button, since, spring_at, text,
};
use crate::star_thief::{EASE_IN, frames, tween};
use crate::surface::{PressFrame, ms, page_is_dark, paint_graded_surface, rgb_a, shadow};

type SwallowHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A button that is swallowed by its own icon.
///
/// ```ignore
/// BlackHoleButton::new("delete").on_swallow(|_, _| println!("gone"))
/// ```
#[derive(IntoElement)]
pub struct BlackHoleButton {
    id: ElementId,
    label: SharedString,
    gone_label: SharedString,
    reset_after: Duration,
    disabled: bool,
    on_swallow: Option<SwallowHandler>,
    on_click: Option<ClickHandler>,
}

impl BlackHoleButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Delete forever".into(),
            gone_label: "Gone".into(),
            reset_after: Duration::from_millis(1500),
            disabled: false,
            on_swallow: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label once everything is gone.
    pub fn gone_label(mut self, label: impl Into<SharedString>) -> Self {
        self.gone_label = label.into();
        self
    }

    /// How long before the label comes back.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = reset_after;
        self
    }

    /// Fired on click, as the first letter falls.
    pub fn on_swallow(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_swallow = Some(Rc::new(handler));
        self
    }

    /// Fired before `on_swallow`. Call `window.prevent_default()` to stop the fall.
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
const GAP: f32 = 10.0;
const HOLE: f32 = 18.0;
const CORNER: f32 = 10.0;
const MIDDLE: f32 = HEIGHT / 2.0;
const CENTER: V2 = (PAD_LEFT + HOLE / 2.0, MIDDLE);

const IN_OUT: Easing = Easing::EASE_IN_OUT;
/// Tailwind's `ease-in` and `ease-out`.
const SPIN_UP: Easing = Easing::CubicBezier(0.4, 0.0, 1.0, 1.0);
const SPIN_DOWN: Easing = Easing::CubicBezier(0.0, 0.0, 0.2, 1.0);

/// The letters fall for this long, whatever the length of the label.
const FALL: f32 = 0.62;
/// One letter's fall.
const DROP: f32 = 0.3;
const TOTAL_MS: u64 = 1100;
const TOTAL: f32 = 1.1;
/// The button has stopped shaking this long after it came back.
const BACK: f32 = 0.7;

/// Hot gas around the edge: `(share of the circle, colour)`.
const GAS: [(f32, u32); 5] = [
    (0.0, 0xff7a18),
    (0.25, 0xffd9a0),
    (0.45, 0xff7a18),
    (0.70, 0x7a2a00),
    (1.0, 0xff7a18),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Falling,
    Gone,
}

struct HoleState {
    phase: Phase,
    since: Option<Instant>,
    press: Press,
    spin: Glide,
    label: Glide,
    gone: Glide,
    reset_after: Duration,
    task: Option<Task<()>>,
}

impl Pressed for HoleState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl HoleState {
    fn enter(&mut self, phase: Phase, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.phase = phase;
        self.since = Some(now);
        match phase {
            Phase::Idle => {
                self.label = Glide::new(0.0);
                self.label
                    .head_for(1.0, now, 0.0, Curve::Ease(0.25, IN_OUT));
            }
            _ => self.label = Glide::new(0.0),
        }
        let (gone, delay) = if phase == Phase::Gone {
            (1.0, 0.12)
        } else {
            (0.0, 0.0)
        };
        self.gone
            .head_for(gone, now, delay, Curve::Ease(0.18, IN_OUT));
        let next = match phase {
            Phase::Idle => None,
            Phase::Falling => Some((ms(TOTAL_MS), Phase::Gone)),
            Phase::Gone => Some((self.reset_after, Phase::Idle)),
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

impl RenderOnce for BlackHoleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<HoleState>| {
                HoleState {
                    phase: Phase::Idle,
                    since: None,
                    press: Press::new(
                        0.97,
                        (ms(100), Easing::EASE_OUT),
                        (ms(300), Easing::SPRINGY),
                        cx,
                    ),
                    spin: Glide::new(0.0),
                    label: Glide::new(1.0),
                    gone: Glide::new(0.0),
                    reset_after: self.reset_after,
                    task: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        // Dark graded surface on light pages, light on dark ones.
        let light = page_is_dark(window, cx);
        let font = font(FontWeight::MEDIUM, false, window);
        // Every letter falls in on its own.
        let letters = self.label.chars();
        let letters = letters.map(|c| text(c.to_string().into(), &font, window));
        let (letters, word) = spread(letters.collect(), 0.0);
        let gone = text(self.gone_label.clone(), &font, window);
        // Both labels share one cell, so the width never changes.
        let width = PAD_LEFT + HOLE + GAP + word.max(gone.width.as_f32()) + PAD_RIGHT;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.reset_after = self.reset_after;
            let (spin, curve) = if s.phase == Phase::Falling {
                (1080.0, Curve::Ease(TOTAL, SPIN_UP))
            } else if s.press.hovered && !disabled {
                (360.0, Curve::Ease(0.7, SPIN_DOWN))
            } else {
                (0.0, Curve::Ease(0.7, SPIN_DOWN))
            };
            s.spin.head_for(spin, now, 0.0, curve);
            let t = since(s.since, now);
            let face = Face {
                width,
                letters,
                gone,
                phase: s.phase,
                t,
                spin: s.spin.value(now),
                shown: (s.label.value(now), s.gone.value(now)),
                scale: s.press.scale(now),
                light,
                focus: ring,
            };
            let animating = match s.phase {
                Phase::Falling => true,
                Phase::Gone => t < BACK,
                Phase::Idle => false,
            } || s.press.is_animating(now)
                || s.spin.is_animating(now)
                || s.label.is_animating(now)
                || s.gone.is_animating(now);
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let phase = face.phase;
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(if phase == Phase::Gone {
            self.gone_label
        } else {
            self.label
        });
        let button = wire(button, &state, &focus, disabled)
            .when(!disabled && phase != Phase::Idle, |el| el.cursor_default());
        if disabled {
            return button;
        }
        let (on_click, on_swallow) = (self.on_click, self.on_swallow);
        button.on_click(move |event, window, cx| {
            // Nothing gets out, and nothing else gets in.
            if state.read(cx).phase != Phase::Idle {
                return;
            }
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            if let Some(handler) = &on_swallow {
                handler(window, cx);
            }
            state.update(cx, |s, cx| s.enter(Phase::Falling, cx));
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    /// Each letter and its left edge in the label.
    letters: Vec<(ShapedLine, f32)>,
    gone: ShapedLine,
    phase: Phase,
    /// Seconds since the phase began.
    t: f32,
    spin: f32,
    /// Opacity of the label and of the one that replaces it.
    shown: V2,
    scale: f32,
    light: bool,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let page = Affine::translate(origin.0, origin.1);
        let at = page.then(Affine::scale(self.scale, self.scale).about((self.width / 2.0, MIDDLE)));
        if let Some(focus) = self.focus {
            focus.paint(self.width, CORNER, at, window);
        }
        let surface = PressFrame {
            scale: 1.0,
            brightness: 1.0,
            light: self.light,
            animating: false,
        };
        // The button's own body goes in last, and comes back with a bang.
        let body = body(self.phase, self.t);
        if body == (1.0, 1.0, 0.0) {
            let bounds = at.bounds((0.0, 0.0), (self.width, HEIGHT));
            paint_graded_surface(bounds, surface, px(CORNER * self.scale), window);
        } else if body.0 > 0.002 && body.1 > 0.002 {
            let squeeze = Affine::scale(body.0, body.1).then(Affine::rotate(body.2));
            let at = at.then(squeeze.about(CENTER));
            paint_turned_face(self.width, CORNER, &surface, at, None, window);
        }

        self.paint_hole(at, window);

        let left = PAD_LEFT + HOLE + GAP;
        let ink = surface.text();
        if self.phase == Phase::Falling {
            let step = (FALL - DROP) / (self.letters.len().max(2) - 1) as f32;
            for (i, (line, x)) in self.letters.iter().enumerate() {
                let middle = (left + x + line.width.as_f32() / 2.0, MIDDLE);
                let fall = fall(self.t - i as f32 * step);
                let stretched = Affine::translate((CENTER.0 - middle.0) * fall.way, 0.0)
                    .then(Affine::scale(fall.wide, fall.high));
                let at = at.then(stretched.about(middle));
                let ink = ink.opacity(fall.opacity);
                paint_letters(line, (left + x, MIDDLE), ink, at, None, window);
            }
        } else {
            let ink = ink.opacity(self.shown.0);
            for (line, x) in &self.letters {
                paint_letters(line, (left + x, MIDDLE), ink, at, None, window);
            }
        }
        let ink = ink.opacity(self.shown.1);
        paint_letters(&self.gone, (left, MIDDLE), ink, at, None, window);
    }

    fn paint_hole(&self, at: Affine, window: &mut Window) {
        let scale = hole(self.phase, self.t);
        let at = at.then(Affine::scale(scale, scale).about(CENTER));
        if self.phase == Phase::Gone && self.t < 0.5 {
            // The shock wave of the bang, 26px wide with a 2px edge.
            let grown = tween(self.t, 0.0, 0.5, 0.4, 3.4, Easing::EASE_OUT);
            let opacity = tween(self.t, 0.0, 0.5, 1.0, 0.0, Easing::EASE_OUT);
            let circle = |radius: f32, back: bool| {
                let turn = if back { -TAU } else { TAU };
                (0..64)
                    .map(|i| {
                        let (sin, cos) = (turn * i as f32 / 64.0).sin_cos();
                        let r = radius * grown;
                        at.apply((CENTER.0 + r * cos, CENTER.1 + r * sin))
                    })
                    .collect::<Vec<_>>()
            };
            let ring = [circle(13.0, false), circle(11.0, true)];
            fill_polygons(ring, rgb_a(0xffb35c, opacity), window);
        }
        self.paint_gas(at, window);
        let radius = 6.0 * at.factor();
        let (x, y) = at.apply(CENTER);
        let bounds = gpui::Bounds {
            origin: gpui::point(px(x - radius), px(y - radius)),
            size: gpui::size(px(radius * 2.0), px(radius * 2.0)),
        };
        // The spread is part of the box, because GPUI wouldn't round it.
        let zoom = at.factor();
        window.paint_drop_shadows(
            bounds.dilate(px(zoom)),
            px(radius + zoom).into(),
            &[shadow(0.0, 0.0, 3.0 * zoom, 0.0, rgb_a(0, 1.0), false)],
        );
        fill_disc(CENTER, 6.0, rgb_a(0, 1.0), at, window);
    }

    /// A conic gradient: thin wedges of one colour each, side by side.
    fn paint_gas(&self, at: Affine, window: &mut Window) {
        const WEDGES: usize = 60;
        let everything = window.content_mask().bounds;
        fill_disc(CENTER, 8.75, gas(0.0), at, window);
        // Each wedge reaches under the next one, so no seam shows. One layer,
        // so they are all rasterized together.
        window.paint_layer(everything, |window| {
            for i in 0..WEDGES {
                let rim = |i: usize| {
                    let turn = (self.spin - 90.0).to_radians() + TAU * i as f32 / WEDGES as f32;
                    let (sin, cos) = turn.sin_cos();
                    at.apply((CENTER.0 + 9.0 * cos, CENTER.1 + 9.0 * sin))
                };
                let next = rim((i + 2).min(WEDGES));
                let wedge = vec![at.apply(CENTER), rim(i), rim(i + 1), next];
                let color = gas((i as f32 + 0.5) / WEDGES as f32);
                fill_polygons([wedge], color, window);
            }
        });
    }
}

fn gas(share: f32) -> gpui::Hsla {
    let next = GAS
        .iter()
        .position(|stop| stop.0 >= share)
        .unwrap_or(1)
        .max(1);
    let (a, b) = (GAS[next - 1], GAS[next]);
    let t = (share - a.0) / (b.0 - a.0);
    mix(rgb_a(a.1, 1.0), rgb_a(b.1, 1.0), t)
}

/// Width, height and turn of the button's body, `t` seconds into a phase.
fn body(phase: Phase, t: f32) -> (f32, f32, f32) {
    match phase {
        Phase::Falling => {
            let keys = |values: [f32; 4]| {
                let times = [0.0, FALL / TOTAL, 0.68, 0.92];
                let keys = [0, 1, 2, 3].map(|i| (times[i], values[i], EASE_IN));
                frames(t, 0.0, TOTAL, &keys)
            };
            (
                keys([1.0, 1.0, 1.02, 0.0]),
                keys([1.0, 1.0, 0.9, 0.0]),
                keys([0.0, 0.0, 0.0, -8.0]),
            )
        }
        Phase::Gone if t < BACK => {
            let back = spring_at(t, 520.0, 24.0);
            (back, back, -8.0 * (1.0 - back))
        }
        _ => (1.0, 1.0, 0.0),
    }
}

/// Size of the hole.
fn hole(phase: Phase, t: f32) -> f32 {
    match phase {
        Phase::Falling => {
            let keys = [
                (0.0, 1.0, IN_OUT),
                (0.2, 1.25, IN_OUT),
                (0.55, 1.5, IN_OUT),
                (0.85, 1.7, IN_OUT),
                (1.0, 0.5, IN_OUT),
            ];
            frames(t, 0.0, TOTAL, &keys)
        }
        Phase::Gone if t < BACK => 1.0 - 0.5 * (1.0 - spring_at(t, 520.0, 18.0)),
        _ => 1.0,
    }
}

struct Fall {
    /// Share of the way to the hole.
    way: f32,
    wide: f32,
    high: f32,
    opacity: f32,
}

/// A letter, `t` seconds after it let go: pulled long first, then swallowed.
fn fall(t: f32) -> Fall {
    let keys = |a: f32, b: f32, c: f32| {
        let keys = [(0.0, a, EASE_IN), (0.45, b, EASE_IN), (1.0, c, EASE_IN)];
        frames(t, 0.0, DROP, &keys)
    };
    Fall {
        way: keys(0.0, 0.12, 1.0),
        wide: keys(1.0, 2.1, 0.2),
        high: keys(1.0, 0.55, 0.1),
        opacity: keys(1.0, 1.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_ends_up_in_the_hole() {
        let end = fall(DROP);
        assert_eq!((end.way, end.opacity), (1.0, 0.0));
        let (wide, high, _) = body(Phase::Falling, TOTAL);
        assert_eq!((wide, high), (0.0, 0.0));
    }

    #[test]
    fn it_comes_back_as_it_was() {
        assert_eq!(body(Phase::Gone, 0.0).0, 0.0);
        assert!((hole(Phase::Gone, 0.0) - 0.5).abs() < 1e-6);
        let (wide, _, turn) = body(Phase::Gone, BACK - 0.01);
        assert!((wide - 1.0).abs() < 0.001 && turn.abs() < 0.01);
        assert_eq!(body(Phase::Idle, 0.0), (1.0, 1.0, 0.0));
    }

    #[test]
    fn the_gas_closes_the_circle() {
        assert!((gas(0.0).h - gas(1.0).h).abs() < 1e-5);
        assert_eq!(gas(0.25), rgb_a(0xffd9a0, 1.0));
    }
}
