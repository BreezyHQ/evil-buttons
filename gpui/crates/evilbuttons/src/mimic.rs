//! MimicButton: it says it's just a button. Come close and it opens its eyes and
//! its mouth, and a click gets you bitten.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, Hsla, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Styled, Task, Window, prelude::FluentBuilder,
};
use std::rc::Rc;

use crate::interaction::{ClickHandler, wire};
use crate::letters::paint_letters;
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, FocusRing, Glide, HEIGHT, Press, Pressed, V2, fill_disc, fill_polygons,
    fill_rounded, font, paint_text, paint_turned_face, painted_button, since, text,
};
use crate::star_thief::{frames, tween};
use crate::surface::{PressFrame, page_is_dark, paint_graded_surface, rgb_a};

type BiteHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A button that isn't one. It bites whoever clicks it.
///
/// ```ignore
/// MimicButton::new("chest").on_bite(|_, _| println!("chomp"))
/// ```
#[derive(IntoElement)]
pub struct MimicButton {
    id: ElementId,
    label: SharedString,
    fed_label: SharedString,
    reset_after: Duration,
    disabled: bool,
    on_bite: Option<BiteHandler>,
    on_click: Option<ClickHandler>,
}

impl MimicButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Just a button".into(),
            fed_label: "Delicious".into(),
            reset_after: Duration::from_millis(1600),
            disabled: false,
            on_bite: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label once it has eaten.
    pub fn fed_label(mut self, label: impl Into<SharedString>) -> Self {
        self.fed_label = label.into();
        self
    }

    /// How long before it is hungry again.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = reset_after;
        self
    }

    /// Fired on click, at the first bite.
    pub fn on_bite(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_bite = Some(Rc::new(handler));
        self
    }

    /// Fired before `on_bite`. Call `window.prevent_default()` to stop the bite.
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

const CHOMP: Duration = Duration::from_millis(760);
const CHOMP_SECS: f32 = 0.76;
/// How long the mouth takes to close for good.
const SWALLOW: f32 = 0.15;
/// How far each jaw moves while the mouth is open.
const GAPE: f32 = 7.0;
/// Where the eyes hide behind the top edge, and where they look over it.
const HIDDEN: f32 = 4.0;
const PEEKING: f32 = -16.0;
const TEETH: usize = 9;

const THROAT: u32 = 0x5c0a12;
const TOOTH: u32 = 0xf6f0df;
const EYE: u32 = 0xffd23f;
const LID: u32 = 0x171717;
const PUPIL: u32 = 0x0a0a0a;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Chomping,
    Fed,
}

struct MimicState {
    phase: Phase,
    since: Option<Instant>,
    press: Press,
    gape: Glide,
    eyes: Glide,
    labels: [Glide; 2],
    reset_after: Duration,
    task: Option<Task<()>>,
}

impl Pressed for MimicState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl MimicState {
    fn enter(&mut self, phase: Phase, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.phase = phase;
        self.since = Some(now);
        let fed = phase == Phase::Fed;
        for (label, shown) in self.labels.iter_mut().zip([!fed, fed]) {
            let fade = Curve::Ease(0.15, Easing::STANDARD);
            label.head_for(shown as u8 as f32, now, 0.0, fade);
        }
        let next = match phase {
            Phase::Idle => None,
            Phase::Chomping => Some((CHOMP, Phase::Fed)),
            Phase::Fed => Some((self.reset_after, Phase::Idle)),
        };
        self.task = next.map(|(after, next)| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |s, cx| s.enter(next, cx)).ok();
            })
        });
        cx.notify();
    }

    /// Opens or shuts the mouth and the eyes. `near` is hover or keyboard focus.
    fn react(&mut self, near: bool, now: Instant) {
        let springy = Curve::Ease(0.3, Easing::SPRINGY);
        let (gape, curve) = match self.phase {
            Phase::Idle => (if near { GAPE } else { 0.0 }, springy),
            Phase::Chomping => (GAPE, Curve::Ease(0.075, Easing::STANDARD)),
            Phase::Fed => (0.0, Curve::Ease(SWALLOW, Easing::Linear)),
        };
        self.gape.head_for(gape, now, 0.0, curve);
        let up = self.phase == Phase::Chomping || (self.phase == Phase::Idle && near);
        let eyes = if up { PEEKING } else { HIDDEN };
        self.eyes.head_for(eyes, now, 0.0, springy);
    }
}

impl RenderOnce for MimicButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<MimicState>| {
                MimicState {
                    phase: Phase::Idle,
                    since: None,
                    // It doesn't shrink. It bites.
                    press: Press::new(
                        1.0,
                        (Duration::ZERO, Easing::Linear),
                        (Duration::ZERO, Easing::Linear),
                        cx,
                    ),
                    gape: Glide::new(0.0),
                    eyes: Glide::new(HIDDEN),
                    labels: [Glide::new(1.0), Glide::new(0.0)],
                    reset_after: self.reset_after,
                    task: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        // Dark graded surface on light pages, light on dark ones.
        let light = page_is_dark(window, cx);
        let font = font(FontWeight::MEDIUM, false, window);
        let labels = [self.label.clone(), self.fed_label.clone()].map(|s| text(s, &font, window));
        // Both labels share one cell, so the width never changes.
        let widest = labels.iter().map(|l| l.width.as_f32()).fold(0.0, f32::max);
        let width = PAD * 2.0 + widest;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.reset_after = self.reset_after;
            s.react(!disabled && (s.press.hovered || ring.is_some()), now);
            let t = since(s.since, now);
            let bite = match s.phase {
                Phase::Idle => 0.0,
                Phase::Chomping => chew(t),
                Phase::Fed => tween(t, 0.0, SWALLOW, -GAPE, 0.0, Easing::Linear),
            };
            let face = Face {
                width,
                labels,
                shown: s.labels.map(|label| label.value(now)),
                gape: s.gape.value(now) + bite,
                eyes: s.eyes.value(now),
                shake: if s.phase == Phase::Chomping {
                    shake(t)
                } else {
                    (0.0, 0.0)
                },
                surface: PressFrame {
                    scale: 1.0,
                    brightness: 1.0,
                    light,
                    animating: false,
                },
                focus: ring,
            };
            let animating = match s.phase {
                Phase::Idle => false,
                Phase::Chomping => true,
                Phase::Fed => t < SWALLOW,
            } || s.gape.is_animating(now)
                || s.eyes.is_animating(now)
                || s.labels.iter().any(|label| label.is_animating(now));
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let phase = state.read(cx).phase;
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(if phase == Phase::Fed {
            self.fed_label
        } else {
            self.label
        });
        let button = wire(button, &state, &focus, disabled)
            .when(!disabled && phase != Phase::Idle, |el| el.cursor_default());
        if disabled {
            return button;
        }
        let (on_click, on_bite) = (self.on_click, self.on_bite);
        button.on_click(move |event, window, cx| {
            // Not with its mouth full.
            if state.read(cx).phase != Phase::Idle {
                return;
            }
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            if let Some(handler) = &on_bite {
                handler(window, cx);
            }
            state.update(cx, |s, cx| s.enter(Phase::Chomping, cx));
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    labels: [ShapedLine; 2],
    shown: [f32; 2],
    /// How far each jaw is from being shut.
    gape: f32,
    eyes: f32,
    /// Movement and turn of the whole head.
    shake: V2,
    surface: PressFrame,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let page = Affine::translate(origin.0, origin.1);
        if let Some(focus) = self.focus {
            focus.paint(self.width, CORNER, page, window);
        }
        let (x, turn) = self.shake;
        let at = page
            .then(Affine::translate(x, 0.0))
            .then(Affine::rotate(turn).about((self.width / 2.0, MIDDLE)));
        // They come up from behind the top edge.
        if self.eyes < 1.5 {
            self.paint_eyes(at, window);
        }

        if self.gape.abs() < 0.01 && at.is_plain() {
            let bounds = at.bounds((0.0, 0.0), (self.width, HEIGHT));
            paint_graded_surface(bounds, self.surface, gpui::px(CORNER), window);
            self.paint_labels(at, None, window);
            return;
        }
        let throat = (self.width - 8.0, 16.0);
        fill_rounded(
            (4.0, MIDDLE - 8.0),
            throat,
            0.0,
            rgb_a(THROAT, 1.0),
            at,
            window,
        );
        let jaws =
            [-1.0, 1.0].map(|side| (side, at.then(Affine::translate(0.0, side * self.gape))));
        for (side, at) in jaws {
            self.paint_teeth(side, at, window);
        }
        for (side, at) in jaws {
            // The lower lip reaches up a little, so no gap shows between them.
            let rows = if side < 0.0 {
                (-2.0, MIDDLE)
            } else {
                (MIDDLE - 0.6, HEIGHT + 2.0)
            };
            paint_turned_face(self.width, CORNER, &self.surface, at, Some(rows), window);
            self.paint_labels(at, Some(rows), window);
        }
    }

    fn paint_labels(&self, at: Affine, rows: Option<V2>, window: &mut Window) {
        for (label, shown) in self.labels.iter().zip(self.shown) {
            let from = ((self.width - label.width.as_f32()) / 2.0, MIDDLE);
            let ink = self.surface.text().opacity(shown);
            match rows {
                Some((y0, y1)) => {
                    let cut = |p: V2| (p.1 - y0).min(y1 - p.1);
                    paint_letters(label, from, ink, at, Some(&cut), window);
                }
                None => paint_text(label, from, ink, at, window),
            }
        }
    }

    fn paint_teeth(&self, side: f32, at: Affine, window: &mut Window) {
        let each = (self.width - 12.0) / TEETH as f32;
        let teeth = (0..TEETH).map(|i| {
            let x = 6.0 + each * i as f32;
            [(0.04, 0.0), (0.96, 0.0), (0.5, 6.0)]
                .map(|(dx, dy)| at.apply((x + each * dx, MIDDLE - side * dy)))
                .to_vec()
        });
        let ivory: Hsla = rgb_a(TOOTH, 1.0);
        fill_polygons(teeth.map(wound), ivory, window);
    }

    fn paint_eyes(&self, at: Affine, window: &mut Window) {
        let y = 6.0 + self.eyes;
        for x in [-9.0, 9.0].map(|dx| self.width / 2.0 + dx) {
            fill_disc((x, y), 7.5, rgb_a(LID, 1.0), at, window);
            fill_disc((x, y), 6.0, rgb_a(EYE, 1.0), at, window);
            let pupil = rgb_a(PUPIL, 1.0);
            fill_rounded((x - 1.5, y - 4.0), (3.0, 8.0), 1.5, pupil, at, window);
        }
    }
}

/// Upper and lower teeth wind opposite ways; one path wants them alike.
fn wound(mut tooth: Vec<V2>) -> Vec<V2> {
    if tooth[2].1 < tooth[0].1 {
        tooth.reverse();
    }
    tooth
}

/// How much further the jaws open (or, below zero, shut) `t` seconds into a chomp.
fn chew(t: f32) -> f32 {
    let times = [0.0, 0.14, 0.26, 0.46, 0.58, 0.78, 0.9];
    let gape = [0.0, 3.0, -GAPE, 0.0, -GAPE, 0.0, -GAPE];
    let keys = [0, 1, 2, 3, 4, 5, 6].map(|i| (times[i], gape[i], Easing::EASE_IN_OUT));
    frames(t, 0.0, CHOMP_SECS, &keys)
}

/// How the head moves and turns while it chews.
fn shake(t: f32) -> V2 {
    let keys = |values: [f32; 6]| {
        let keys = [0, 1, 2, 3, 4, 5].map(|i| (i as f32 / 5.0, values[i], Easing::EASE_IN_OUT));
        frames(t, 0.0, CHOMP_SECS, &keys)
    };
    (
        keys([0.0, -2.0, 2.0, -2.0, 1.0, 0.0]),
        keys([0.0, -2.5, 2.5, -2.0, 2.0, 0.0]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_bites_three_times_and_keeps_its_mouth_shut() {
        let shut = |t: f32| (chew(t * CHOMP_SECS) + GAPE).abs() < 1e-3;
        assert!([0.26, 0.58, 0.9, 1.0].into_iter().all(shut));
        assert!(![0.0, 0.14, 0.46, 0.78].into_iter().any(shut));
    }

    #[test]
    fn it_ends_where_it_started() {
        assert_eq!(shake(0.0), (0.0, 0.0));
        assert_eq!(shake(CHOMP_SECS), (0.0, 0.0));
    }
}
