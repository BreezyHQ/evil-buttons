//! SendButton: the paper plane flies off. Your message is delivered, seen,
//! almost answered, and then left on read.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, Hsla, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Styled, Task, Window, prelude::FluentBuilder,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, wire};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, Fade, FocusRing, Glide, HEIGHT, Press, Pressed, RADIUS, Runs, V2,
    fill_icon_with_edge, fill_polygons, font, paint_pill, paint_text, painted_button, since,
    stroke_icon, svg, text,
};
use crate::star_thief::{frames, rounded_outline};
use crate::surface::{ms, rgb_a};

type SendHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A send button that tells the whole sad story of a message.
///
/// ```ignore
/// SendButton::new("send").on_send(|_, _| println!("sent"))
/// ```
#[derive(IntoElement)]
pub struct SendButton {
    id: ElementId,
    label: SharedString,
    delivered_label: SharedString,
    seen_label: SharedString,
    ghosted_label: SharedString,
    leave_on_read: bool,
    reset_after: Duration,
    disabled: bool,
    on_send: Option<SendHandler>,
    on_click: Option<ClickHandler>,
}

impl SendButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Send".into(),
            delivered_label: "Delivered".into(),
            seen_label: "Seen".into(),
            ghosted_label: "Left on read".into(),
            leave_on_read: true,
            reset_after: ms(2000),
            disabled: false,
            on_send: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label once the message has landed.
    pub fn delivered_label(mut self, label: impl Into<SharedString>) -> Self {
        self.delivered_label = label.into();
        self
    }

    /// Label once it has been read.
    pub fn seen_label(mut self, label: impl Into<SharedString>) -> Self {
        self.seen_label = label.into();
        self
    }

    /// Label once the reply doesn't come.
    pub fn ghosted_label(mut self, label: impl Into<SharedString>) -> Self {
        self.ghosted_label = label.into();
        self
    }

    /// Play the whole sad story. Turn it off to stop at `delivered_label`.
    pub fn leave_on_read(mut self, leave_on_read: bool) -> Self {
        self.leave_on_read = leave_on_read;
        self
    }

    /// How long the last label stays up. Defaults to 2000ms.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = reset_after;
        self
    }

    /// Fired on click, as the plane takes off.
    pub fn on_send(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_send = Some(Rc::new(handler));
        self
    }

    /// Fired before `on_send`. Call `window.prevent_default()` to stop the send.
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

// send from Lucide, ISC License.
const PLANE: &str = "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z";
const CREASE: &str = "m21.854 2.147-10.94 10.939";
/// Two ticks. They turn blue when the message has been read.
const TICKS: [&str; 2] = ["m2 12.5 5 5L17 7", "m12.5 16.8.8.7L23 7.5"];

const BLUE: u32 = 0x0069d9;
const PAD: f32 = 16.0;
const ICON: f32 = 16.0;
const ICON_GAP: f32 = 8.0;
const TICK: f32 = 18.0;
const TICK_GAP: f32 = 6.0;
const DOT: f32 = 6.0;
const DOT_GAP: f32 = 4.0;

const IN_OUT: Easing = Easing::EASE_IN_OUT;
const FLIGHT: f32 = 0.62;

/// The plane, its crease, and the ticks.
fn icons() -> &'static (Runs, Runs, Runs) {
    static RUNS: OnceLock<(Runs, Runs, Runs)> = OnceLock::new();
    RUNS.get_or_init(|| {
        let ticks = TICKS.iter().flat_map(|d| svg(d)).collect();
        (svg(PLANE), svg(CREASE), ticks)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Sending,
    Delivered,
    Seen,
    Typing,
    Ghosted,
}

/// The phases with a label, next to the ticks.
const REPLIES: [Phase; 3] = [Phase::Delivered, Phase::Seen, Phase::Ghosted];

impl Phase {
    /// What happens next on its own, and how soon.
    fn next(self, leave_on_read: bool, reset_after: Duration) -> Option<(Duration, Self)> {
        match self {
            Phase::Idle => None,
            Phase::Sending => Some((ms(620), Phase::Delivered)),
            Phase::Delivered if leave_on_read => Some((ms(1000), Phase::Seen)),
            Phase::Seen => Some((ms(900), Phase::Typing)),
            Phase::Typing => Some((ms(1900), Phase::Ghosted)),
            Phase::Delivered | Phase::Ghosted => Some((reset_after, Phase::Idle)),
        }
    }
}

/// Where the plane is, `t` seconds after take-off.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Plane {
    x: f32,
    y: f32,
    turn: f32,
    scale: f32,
    opacity: f32,
}

fn fly(t: f32) -> Plane {
    let keys = |values: [f32; 4]| {
        let times = [0.0, 0.28, 0.66, 1.0];
        let keys = [0, 1, 2, 3].map(|i| (times[i], values[i], IN_OUT));
        frames(t, 0.0, FLIGHT, &keys)
    };
    Plane {
        x: keys([0.0, -7.0, 58.0, 104.0]),
        y: keys([0.0, 5.0, -26.0, -62.0]),
        turn: keys([0.0, 10.0, 14.0, -6.0]),
        scale: keys([1.0, 0.9, 1.1, 0.7]),
        opacity: keys([1.0, 1.0, 1.0, 0.0]),
    }
}

struct SendState {
    phase: Phase,
    since: Option<Instant>,
    sent: Option<Instant>,
    press: Press,
    pill: Fade,
    ticks: Fade,
    /// How much of the first label shows, then of each reply.
    label: Glide,
    replies: [Glide; 3],
    /// A new plane fades in after a reset: opacity, then scale.
    ready: [Glide; 2],
    task: Option<Task<()>>,
    // Latest props, so timers see current values.
    leave_on_read: bool,
    reset_after: Duration,
}

impl Pressed for SendState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

fn tick_color(phase: Phase) -> Hsla {
    if phase == Phase::Delivered {
        rgb_a(0xffffff, 0.75)
    } else {
        rgb_a(0x8be9ff, 1.0)
    }
}

impl SendState {
    fn enter(&mut self, phase: Phase, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.phase = phase;
        self.since = Some(now);
        let idle = phase == Phase::Idle;
        self.label
            .head_for(idle as u8 as f32, now, 0.0, Curve::Ease(0.15, IN_OUT));
        for (reply, shown_in) in self.replies.iter_mut().zip(REPLIES) {
            let (to, duration) = if phase == shown_in {
                (1.0, 0.2)
            } else {
                (0.0, 0.1)
            };
            reply.head_for(to, now, 0.0, Curve::Ease(duration, Easing::EASE_OUT));
        }
        self.ticks
            .set(tick_color(phase), now, ms(300), Easing::STANDARD);
        match phase {
            Phase::Sending => self.sent = Some(now),
            Phase::Idle => {
                self.ready = [Glide::new(0.0), Glide::new(0.4)];
                for glide in &mut self.ready {
                    glide.head_for(1.0, now, 0.0, Curve::Ease(0.25, IN_OUT));
                }
            }
            _ => {}
        }
        let next = phase.next(self.leave_on_read, self.reset_after);
        self.task = next.map(|(after, _)| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |s, cx| {
                    if let Some((_, next)) = s.phase.next(s.leave_on_read, s.reset_after) {
                        s.enter(next, cx);
                    }
                })
                .ok();
            })
        });
        cx.notify();
    }
}

impl RenderOnce for SendButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<SendState>| {
                SendState {
                    phase: Phase::Idle,
                    since: None,
                    sent: None,
                    press: Press::new(
                        0.97,
                        (ms(100), Easing::EASE_OUT),
                        (ms(300), Easing::SPRINGY),
                        cx,
                    ),
                    pill: Fade::new(rgb_a(BLUE, 1.0)),
                    ticks: Fade::new(tick_color(Phase::Idle)),
                    label: Glide::new(1.0),
                    replies: [Glide::new(0.0); 3],
                    ready: [Glide::new(1.0); 2],
                    task: None,
                    leave_on_read: self.leave_on_read,
                    reset_after: self.reset_after,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let phase = state.read(cx).phase;
        let font = font(FontWeight::MEDIUM, false, window);
        let label = text(self.label.clone(), &font, window);
        let replies = [
            self.delivered_label.clone(),
            self.seen_label.clone(),
            self.ghosted_label.clone(),
        ]
        .map(|s| text(s, &font, window));
        // Every state shares one cell, so the width never changes.
        let cell = replies
            .iter()
            .map(|l| TICK + TICK_GAP + l.width.as_f32())
            .fold(ICON + ICON_GAP + label.width.as_f32(), f32::max);
        let width = cell + PAD * 2.0;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.leave_on_read = self.leave_on_read;
            s.reset_after = self.reset_after;
            // The colour goes out of it too.
            let pill = match (phase, s.press.hovered && !disabled) {
                (Phase::Ghosted, _) => 0x525252,
                (_, true) => 0x005fc4,
                (_, false) => BLUE,
            };
            s.pill.set(rgb_a(pill, 1.0), now, ms(300), Easing::SPRINGY);
            let flown = since(s.sent, now);
            let plane = if phase == Phase::Idle {
                let [opacity, scale] = s.ready.map(|glide| glide.value(now));
                Some(Plane {
                    opacity,
                    scale,
                    ..fly(0.0)
                })
            } else {
                (flown < FLIGHT).then(|| fly(flown))
            };
            let face = Face {
                width,
                label,
                replies,
                shown: s.label.value(now),
                replies_shown: s.replies.map(|reply| reply.value(now)),
                plane,
                flying: phase != Phase::Idle,
                typing: (phase == Phase::Typing).then(|| since(s.since, now)),
                scale: s.press.scale(now),
                pill: s.pill.value(now),
                ticks: s.ticks.value(now),
                focus: ring,
            };
            let animating = phase == Phase::Typing
                || (face.flying && flown < FLIGHT)
                || s.press.is_animating(now)
                || s.pill.is_animating(now)
                || s.ticks.is_animating(now)
                || s.label.is_animating(now)
                || s.replies
                    .iter()
                    .chain(&s.ready)
                    .any(|g| g.is_animating(now));
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(match phase {
            Phase::Idle | Phase::Sending => self.label,
            Phase::Delivered => self.delivered_label,
            Phase::Seen | Phase::Typing => self.seen_label,
            Phase::Ghosted => self.ghosted_label,
        });
        let button = wire(button, &state, &focus, disabled)
            .when(!disabled && phase != Phase::Idle, |el| el.cursor_default());
        if disabled {
            return button;
        }
        let (on_click, on_send) = (self.on_click, self.on_send);
        button.on_click(move |event, window, cx| {
            // One message at a time.
            if state.read(cx).phase != Phase::Idle {
                return;
            }
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            if let Some(handler) = &on_send {
                handler(window, cx);
            }
            state.update(cx, |s, cx| s.enter(Phase::Sending, cx));
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    label: ShapedLine,
    replies: [ShapedLine; 3],
    shown: f32,
    replies_shown: [f32; 3],
    /// `None` once it is out of sight.
    plane: Option<Plane>,
    flying: bool,
    /// Seconds since the other side began to type.
    typing: Option<f32>,
    scale: f32,
    pill: Hsla,
    ticks: Hsla,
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
        let white = rgb_a(0xffffff, 1.0);

        for (reply, shown) in self.replies.iter().zip(self.replies_shown) {
            if shown <= 0.0 {
                continue;
            }
            let left = (self.width - TICK - TICK_GAP - reply.width.as_f32()) / 2.0;
            let y = middle + 6.0 * (1.0 - shown);
            let grid = at.then(Affine::icon((left, y - TICK / 2.0), TICK, 24.0));
            let ticks = self.ticks.opacity(shown);
            stroke_icon(&icons().2, grid, 2.4, ticks, window);
            let at_text = (left + TICK + TICK_GAP, y);
            paint_text(reply, at_text, white.opacity(shown), at, window);
        }
        if let Some(t) = self.typing {
            self.paint_dots(t, at, window);
        }

        let left = (self.width - ICON - ICON_GAP - self.label.width.as_f32()) / 2.0;
        paint_text(
            &self.label,
            (left + ICON + ICON_GAP, middle),
            white.opacity(self.shown),
            at,
            window,
        );
        if let Some(plane) = self.plane {
            let corner = (left, middle - ICON / 2.0);
            let pose = Affine::translate(plane.x, plane.y)
                .then(Affine::scale(plane.scale, plane.scale))
                .then(Affine::rotate(plane.turn));
            let grid = at
                .then(pose.about((left + ICON / 2.0, middle)))
                .then(Affine::icon(corner, ICON, 24.0));
            let (body, crease, _) = icons();
            // Filled in the button's own blue, so it still shows up over the page.
            if self.flying {
                let blue = rgb_a(BLUE, plane.opacity);
                fill_icon_with_edge(body, grid, 5.0, blue, window);
            }
            let ink = white.opacity(plane.opacity);
            stroke_icon(body, grid, 2.0, ink, window);
            stroke_icon(crease, grid, 2.0, ink, window);
        }
    }

    /// Somebody is writing back. They won't.
    fn paint_dots(&self, t: f32, at: Affine, window: &mut Window) {
        let left = (self.width - DOT * 3.0 - DOT_GAP * 2.0) / 2.0;
        for i in 0..3 {
            let (lift, opacity) = dot(t - i as f32 * 0.14);
            let corner = (
                left + i as f32 * (DOT + DOT_GAP),
                (HEIGHT - DOT) / 2.0 + lift,
            );
            let circle = rounded_outline(DOT, DOT, DOT / 2.0)
                .into_iter()
                .map(|p| at.apply((p.0 + corner.0, p.1 + corner.1)))
                .collect();
            fill_polygons([circle], rgb_a(0xffffff, opacity), window);
        }
    }
}

/// Lift and opacity of one typing dot, over and over.
fn dot(t: f32) -> V2 {
    let t = t.max(0.0) % 0.7;
    let wave = |rest: f32, top: f32| {
        let keys = [(0.0, rest, IN_OUT), (0.5, top, IN_OUT), (1.0, rest, IN_OUT)];
        frames(t, 0.0, 0.7, &keys)
    };
    (wave(0.0, -3.0), wave(0.35, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(leave_on_read: bool) -> Vec<Phase> {
        let mut phase = Phase::Sending;
        let mut told = vec![phase];
        while let Some((_, next)) = phase.next(leave_on_read, ms(2000)) {
            phase = next;
            told.push(phase);
        }
        told
    }

    #[test]
    fn the_story_ends_on_read_or_at_delivered() {
        use Phase::*;
        assert_eq!(
            story(true),
            [Sending, Delivered, Seen, Typing, Ghosted, Idle]
        );
        assert_eq!(story(false), [Sending, Delivered, Idle]);
    }

    #[test]
    fn the_plane_backs_up_and_then_leaves() {
        assert_eq!(fly(0.0).x, 0.0);
        assert!(fly(FLIGHT * 0.28).x < -6.9);
        let gone = fly(FLIGHT);
        assert_eq!((gone.x, gone.y, gone.opacity), (104.0, -62.0, 0.0));
    }
}
