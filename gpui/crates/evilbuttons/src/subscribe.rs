//! SubscribeButton: a red glow sweeps across and the bell rings. Unsubscribe and
//! the bell falls off.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, Hsla, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Toggled, Window,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, wire};
use crate::motion::{Easing, Instant, Transition};
use crate::social::{
    Affine, Fade, FocusRing, HEIGHT, Press, Pressed, RADIUS, Runs, V2, font, mix, paint_band,
    paint_pill, paint_text, painted_button, pill_outline, since, spring_at, stroke_icon, svg, text,
};
use crate::star_thief::{EASE_IN, frames};
use crate::surface::{ms, page_is_dark, rgb_a};

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A subscribe button with a bell that rings, and falls off when you leave.
///
/// ```ignore
/// SubscribeButton::new("subscribe").on_subscribed_change(|on, _, _| println!("{on}"))
/// ```
#[derive(IntoElement)]
pub struct SubscribeButton {
    id: ElementId,
    label: SharedString,
    subscribed_label: SharedString,
    subscribed: Option<bool>,
    default_subscribed: bool,
    disabled: bool,
    on_subscribed_change: Option<ChangeHandler>,
    on_click: Option<ClickHandler>,
}

impl SubscribeButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Subscribe".into(),
            subscribed_label: "Subscribed".into(),
            subscribed: None,
            default_subscribed: false,
            disabled: false,
            on_subscribed_change: None,
            on_click: None,
        }
    }

    /// Label before subscribing.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label after subscribing.
    pub fn subscribed_label(mut self, label: impl Into<SharedString>) -> Self {
        self.subscribed_label = label.into();
        self
    }

    /// Whether the visitor is subscribed (controlled).
    pub fn subscribed(mut self, subscribed: bool) -> Self {
        self.subscribed = Some(subscribed);
        self
    }

    /// Whether it starts out subscribed (uncontrolled).
    pub fn default_subscribed(mut self, subscribed: bool) -> Self {
        self.default_subscribed = subscribed;
        self
    }

    /// Fired with the next state on click.
    pub fn on_subscribed_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_subscribed_change = Some(Rc::new(handler));
        self
    }

    /// Fired before the state changes. Call `window.prevent_default()` to stop it.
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

// bell from Lucide, ISC License. The clapper swings on its own.
const BELL: &str = "M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326";
const CLAPPER: &str = "M10.268 21a2 2 0 0 0 3.464 0";

const PAD: f32 = 16.0;
const ICON: f32 = 18.0;
const GAP: f32 = 6.0;

/// The bell has stopped ringing by then.
const RING_END: f32 = 1.4;
const DROP_END: f32 = 0.75;

fn bell() -> &'static (Runs, Runs) {
    static BELLS: OnceLock<(Runs, Runs)> = OnceLock::new();
    BELLS.get_or_init(|| (svg(BELL), svg(CLAPPER)))
}

/// Evenly spaced angles over 1.1s, after `delay`.
fn swing(t: f32, delay: f32, angles: [f32; 8]) -> f32 {
    let mut keys = [(0.0, 0.0, Easing::EASE_IN_OUT); 8];
    for (i, angle) in angles.into_iter().enumerate() {
        keys[i] = (i as f32 / 7.0, angle, Easing::EASE_IN_OUT);
    }
    frames(t, 0.22 + delay, 1.1, &keys)
}

/// Angles of the bell and its clapper, `t` seconds after subscribing.
fn ring(t: f32) -> V2 {
    (
        swing(t, 0.0, [0.0, 26.0, -22.0, 17.0, -12.0, 7.0, -3.0, 0.0]),
        swing(t, 0.05, [0.0, -12.0, 14.0, -11.0, 8.0, -4.0, 2.0, 0.0]),
    )
}

/// `(x, y, turn, opacity)` of the bell, `t` seconds after it came off its hook.
fn drop(t: f32) -> (f32, f32, f32, f32) {
    let keys = |up, down| {
        let keys = [
            (0.0, 0.0, Easing::EASE_OUT),
            (0.24, up, EASE_IN),
            (1.0, down, EASE_IN),
        ];
        frames(t, 0.0, DROP_END, &keys)
    };
    let fade = [
        (0.0, 1.0, Easing::EASE_IN_OUT),
        (0.7, 1.0, Easing::EASE_IN_OUT),
        (1.0, 0.0, Easing::EASE_IN_OUT),
    ];
    (
        keys(-1.0, -12.0),
        keys(-7.0, 44.0),
        keys(14.0, -150.0),
        frames(t, 0.0, DROP_END, &fade),
    )
}

struct SubscribeState {
    own: bool,
    shown: bool,
    changed: Option<Instant>,
    press: Press,
    pill: Fade,
    ink: Fade,
    /// 0 = first label, 1 = second.
    swap: Transition,
}

impl Pressed for SubscribeState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl RenderOnce for SubscribeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial = self.subscribed.unwrap_or(self.default_subscribed);
        let dark = page_is_dark(window, cx);
        // The invitation stands out from the page; once subscribed it steps back.
        let colors = |subscribed: bool, hovered: bool| {
            let (pill, ink) = match (subscribed, dark) {
                (true, true) => ([0x262626, 0x404040], 0xfafafa),
                (true, false) => ([0xe5e5e5, 0xd4d4d4], 0x171717),
                (false, true) => ([0xfafafa, 0xe5e5e5], 0x0a0a0a),
                (false, false) => ([0x0a0a0a, 0x262626], 0xfafafa),
            };
            (rgb_a(pill[hovered as usize], 1.0), rgb_a(ink, 1.0))
        };
        let state = window.use_keyed_state(
            self.id.clone(),
            cx,
            |_, cx: &mut Context<SubscribeState>| {
                let (pill, ink) = colors(initial, false);
                SubscribeState {
                    own: initial,
                    shown: initial,
                    changed: None,
                    press: Press::new(
                        0.96,
                        (ms(100), Easing::EASE_OUT),
                        (ms(300), Easing::SPRINGY),
                        cx,
                    ),
                    pill: Fade::new(pill),
                    ink: Fade::new(ink),
                    swap: Transition::new(initial as u8 as f32),
                }
            },
        );

        let now = Instant::now();
        let (controlled, disabled) = (self.subscribed, self.disabled);
        let subscribed = controlled.unwrap_or(state.read(cx).own);
        let font = font(FontWeight::MEDIUM, false, window);
        let labels = [self.label, self.subscribed_label.clone()].map(|s| text(s, &font, window));
        // Both labels share one cell, so the width never changes.
        let widths = [
            labels[0].width.as_f32(),
            ICON + GAP + labels[1].width.as_f32(),
        ];
        let width = widths[0].max(widths[1]) + PAD * 2.0;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            if s.shown != subscribed {
                s.shown = subscribed;
                s.changed = Some(now);
                s.swap
                    .animate_to(subscribed as u8 as f32, ms(200), Easing::EASE_OUT);
            }
            let (pill, ink) = colors(subscribed, s.press.hovered && !disabled);
            s.pill.set(pill, now, ms(300), Easing::SPRINGY);
            s.ink.set(ink, now, ms(300), Easing::SPRINGY);
            let t = since(s.changed, now);
            let face = Face {
                width,
                widths,
                labels,
                subscribed,
                t,
                scale: s.press.scale(now),
                pill: s.pill.value(now),
                ink: s.ink.value(now),
                swap: s.swap.value(now),
                focus: ring,
            };
            let animating = t < if subscribed { RING_END } else { DROP_END }
                || s.press.is_animating(now)
                || s.pill.is_animating(now)
                || s.ink.is_animating(now)
                || s.swap.is_animating(now);
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let label = face.labels[0].text.clone();
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(if subscribed {
            self.subscribed_label
        } else {
            label
        })
        .aria_toggled(if subscribed {
            Toggled::True
        } else {
            Toggled::False
        });

        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let (on_click, on_change) = (self.on_click, self.on_subscribed_change);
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
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    widths: [f32; 2],
    labels: [ShapedLine; 2],
    subscribed: bool,
    /// Seconds since it last changed.
    t: f32,
    scale: f32,
    pill: Hsla,
    ink: Hsla,
    swap: f32,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let middle = HEIGHT / 2.0;
        let at = Affine::translate(origin.0, origin.1)
            .then(Affine::scale(self.scale, self.scale).about((self.width / 2.0, middle)));
        if let Some(focus) = self.focus {
            focus.paint(self.width, RADIUS, at, window);
        }
        paint_pill(self.width, (0.0, self.width), at, self.pill, window);
        if self.subscribed && self.t < 0.7 {
            self.paint_sweep(at, window);
        }

        let s = self.swap;
        paint_text(
            &self.labels[0],
            ((self.width - self.widths[0]) / 2.0, middle - 8.0 * s),
            self.ink.opacity(1.0 - s),
            at,
            window,
        );
        let left = (self.width - self.widths[1]) / 2.0;
        paint_text(
            &self.labels[1],
            (left + ICON + GAP, middle + 8.0 * (1.0 - s)),
            self.ink.opacity(s),
            at,
            window,
        );

        let corner = (left, middle - ICON / 2.0);
        let center = (left + ICON / 2.0, middle);
        if self.subscribed {
            let grown = spring_at(self.t - 0.1, 460.0, 20.0);
            let size = 0.4 + 0.6 * grown;
            let at = at.then(Affine::scale(size, size).about(center));
            let ink = self.ink.opacity(grown.clamp(0.0, 1.0));
            paint_bell(corner, ring(self.t), at, ink, window);
        } else if self.t < DROP_END {
            let (x, y, turn, opacity) = drop(self.t);
            let fall = Affine::translate(x, y).then(Affine::rotate(turn));
            let grey = rgb_a(0x737373, opacity);
            paint_bell(
                corner,
                (0.0, 0.0),
                at.then(fall.about(center)),
                grey,
                window,
            );
        }
    }

    /// A red glow with soft ends crosses the pill, under the label.
    fn paint_sweep(&self, at: Affine, window: &mut Window) {
        let travel = Easing::CubicBezier(0.4, 0.0, 0.4, 1.0).apply(self.t / 0.7);
        let left = self.width * (2.0 * travel - 1.0);
        let (red, pink) = (rgb_a(0xff0033, 1.0), rgb_a(0xff2791, 1.0));
        let stops = [0.0, 0.1, 0.2, 0.3, 0.4, 0.7, 1.0].map(|u: f32| {
            // The glow fades in twice over (its colour and its mask), and out once.
            let opacity = if u < 0.4 {
                (u / 0.4) * (u / 0.4)
            } else {
                ((1.0 - u) / 0.3).min(1.0)
            };
            let color = mix(red, pink, (u - 0.4) / 0.6);
            (
                at.apply((left + u * self.width, 0.0)).0,
                color.opacity(opacity),
            )
        });
        paint_band(&stops, &pill_outline(self.width, at), window);
    }
}

fn paint_bell(corner: V2, (turn, clapper): V2, at: Affine, ink: Hsla, window: &mut Window) {
    let (body, tongue) = bell();
    let hook = (corner.0 + ICON * 0.5, corner.1 + ICON * 0.08);
    let at = at
        .then(Affine::rotate(turn).about(hook))
        .then(Affine::icon(corner, ICON, 24.0));
    stroke_icon(body, at, 1.9, ink, window);
    let at = at.then(Affine::rotate(clapper).about((12.0, 17.0)));
    stroke_icon(tongue, at, 1.9, ink, window);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bell_rings_and_comes_to_rest() {
        assert_eq!(ring(0.1), (0.0, 0.0));
        assert!(ring(0.22 + 1.1 / 7.0).0 > 25.0);
        assert_eq!(ring(RING_END), (0.0, 0.0));
    }

    #[test]
    fn the_bell_hops_before_it_falls() {
        assert!(drop(DROP_END * 0.24).1 < -6.9);
        let (_, y, _, opacity) = drop(DROP_END);
        assert_eq!((y, opacity), (44.0, 0.0));
    }
}
