//! LikeButton: a like and dislike pill on a seesaw. A like swings the thumb and
//! sparks; a dislike tips the pill over and knocks the other thumb up.

use gpui::{
    App, Context, Corners, Entity, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, Role, StatefulInteractiveElement, Styled, Toggled, Window, canvas,
    div, prelude::FluentBuilder, px, quad, transparent_black,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::wire;
use crate::motion::{Easing, Instant, Transition};
use crate::social::{
    Affine, Count, HEIGHT, RADIUS, Roller, Runs, Side, SideFrame, V2, count_width, fill_icon,
    fill_polygons, focus_color, font, grouped, paint_count, paint_pill, since, stroke_icon, svg,
};
use crate::star_thief::{frames, tween};
use crate::surface::{ms, page_background, page_is_dark, rgb_a};

type ChangeHandler = Rc<dyn Fn(Option<LikeValue>, &mut Window, &mut App)>;

/// Which side of a [`LikeButton`] is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LikeValue {
    Like,
    Dislike,
}

/// A like and dislike pill on a seesaw.
///
/// ```ignore
/// LikeButton::new("like").count(4269).on_value_change(|value, _, _| println!("{value:?}"))
/// ```
#[derive(IntoElement)]
pub struct LikeButton {
    id: gpui::ElementId,
    count: u64,
    value: Option<Option<LikeValue>>,
    default_value: Option<LikeValue>,
    disabled: bool,
    on_value_change: Option<ChangeHandler>,
}

impl LikeButton {
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            id: id.into(),
            count: 4269,
            value: None,
            default_value: None,
            disabled: false,
            on_value_change: None,
        }
    }

    /// Likes before the visitor's own. One is added while liked. Defaults to 4269.
    pub fn count(mut self, count: u64) -> Self {
        self.count = count;
        self
    }

    /// The current vote (controlled). Pass `None` for no vote.
    pub fn value(mut self, value: impl Into<Option<LikeValue>>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The starting vote (uncontrolled).
    pub fn default_value(mut self, value: impl Into<Option<LikeValue>>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Fired with the next vote on click. Clicking the same side again clears it.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(Option<LikeValue>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Turns both thumbs off.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

// thumbs-up from Lucide, ISC License.
const THUMB: &str = "M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z";
const CUFF: &str = "M7 10v12";
const THUMB_STROKE: f32 = 1.8;

fn thumb() -> &'static (Runs, Runs) {
    static THUMBS: OnceLock<(Runs, Runs)> = OnceLock::new();
    THUMBS.get_or_init(|| (svg(THUMB), svg(CUFF)))
}

const SPARKS: [u32; 7] = [
    0xff0033, 0xff2791, 0xffb020, 0xff0033, 0xff2791, 0xffb020, 0xff0033,
];

const ICON: f32 = 20.0;
const ICON_TOP: f32 = (HEIGHT - ICON) / 2.0;
const PAD: f32 = 14.0;
const GAP: f32 = 8.0;
const DISLIKE_PAD: f32 = 12.0;

const IN_OUT: Easing = Easing::EASE_IN_OUT;
const OUT: Easing = Easing::EASE_OUT;

/// Every animation a vote starts is over by then.
const VOTE_END: f32 = 0.75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    On,
    /// The other thumb was hit.
    Knocked,
    Off,
}

/// Turn, scale and lift of a thumb.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Swing {
    rotate: f32,
    scale: f32,
    y: f32,
}

const STILL: Swing = Swing {
    rotate: 0.0,
    scale: 1.0,
    y: 0.0,
};

struct Thumb {
    pose: Pose,
    start: Option<Instant>,
    from: Swing,
    fill: Transition,
}

impl Thumb {
    fn new(pose: Pose) -> Self {
        Self {
            pose,
            start: None,
            from: STILL,
            fill: Transition::new((pose == Pose::On) as u8 as f32),
        }
    }

    fn set(&mut self, pose: Pose, now: Instant) {
        if self.pose != pose {
            self.from = self.swing(now);
            self.pose = pose;
            self.start = Some(now);
            let fill = (pose == Pose::On) as u8 as f32;
            self.fill.animate_to(fill, ms(150), Easing::STANDARD);
        }
    }

    /// It winds up, then swings. Knocked, it is thrown into the air.
    fn swing(&self, now: Instant) -> Swing {
        let t = since(self.start, now);
        let keys = |delay, duration, times: &[f32], values: &[f32]| {
            let keys: Vec<_> = times
                .iter()
                .zip(values)
                .map(|(&at, &value)| (at, value, IN_OUT))
                .collect();
            frames(t, delay, duration, &keys)
        };
        let from = self.from;
        match self.pose {
            Pose::On => {
                let times = [0.0, 0.2, 0.48, 0.75, 1.0];
                Swing {
                    rotate: keys(0.0, 0.55, &times, &[0.0, 16.0, -24.0, 6.0, 0.0]),
                    scale: keys(0.0, 0.55, &times, &[1.0, 0.86, 1.24, 0.97, 1.0]),
                    y: tween(t, 0.0, 0.55, from.y, 0.0, IN_OUT),
                }
            }
            Pose::Knocked => {
                let times = [0.0, 0.4, 0.8, 1.0];
                Swing {
                    rotate: keys(0.16, 0.5, &times, &[0.0, -14.0, 8.0, 0.0]),
                    scale: tween(t, 0.16, 0.5, from.scale, 1.0, IN_OUT),
                    y: keys(0.16, 0.5, &times, &[0.0, -9.0, 1.0, 0.0]),
                }
            }
            Pose::Off => Swing {
                rotate: tween(t, 0.0, 0.2, from.rotate, 0.0, IN_OUT),
                scale: tween(t, 0.0, 0.2, from.scale, 1.0, IN_OUT),
                y: tween(t, 0.0, 0.2, from.y, 0.0, IN_OUT),
            },
        }
    }
}

/// The pill is a seesaw: whichever side is hit goes down.
fn tilt(value: Option<LikeValue>, t: f32) -> f32 {
    let side = match value {
        Some(LikeValue::Like) => -1.0,
        Some(LikeValue::Dislike) => 1.0,
        None => return 0.0,
    };
    let keys = [
        (0.0, 0.0, OUT),
        (0.3, 7.0, OUT),
        (0.65, -2.5, OUT),
        (1.0, 0.0, OUT),
    ];
    side * frames(t, 0.14, 0.55, &keys)
}

/// `(x, stretch, opacity)` of spark `i`.
fn spark(i: usize, t: f32) -> (f32, f32, f32) {
    let far = if i % 2 == 1 { 23.0 } else { 28.0 };
    let keys = |a, b, c| frames(t, 0.2, 0.5, &[(0.0, a, OUT), (0.5, b, OUT), (1.0, c, OUT)]);
    (
        keys(9.0, 17.0, far),
        keys(0.0, 1.3, 0.3),
        keys(1.0, 1.0, 0.0),
    )
}

struct LikeState {
    own: Option<LikeValue>,
    shown: Option<LikeValue>,
    voted: Option<Instant>,
    like: Thumb,
    dislike: Thumb,
    /// The like leans away while the cursor is on the dislike.
    lean: Transition,
    count: Roller,
}

fn poses(value: Option<LikeValue>) -> (Pose, Pose) {
    match value {
        Some(LikeValue::Like) => (Pose::On, Pose::Off),
        Some(LikeValue::Dislike) => (Pose::Knocked, Pose::On),
        None => (Pose::Off, Pose::Off),
    }
}

impl LikeState {
    fn new(value: Option<LikeValue>) -> Self {
        let (like, dislike) = poses(value);
        Self {
            own: value,
            shown: value,
            voted: None,
            like: Thumb::new(like),
            dislike: Thumb::new(dislike),
            lean: Transition::new(0.0),
            count: Roller::default(),
        }
    }

    fn show(&mut self, value: Option<LikeValue>, now: Instant) {
        if self.shown != value {
            self.shown = value;
            self.voted = Some(now);
            let (like, dislike) = poses(value);
            self.like.set(like, now);
            self.dislike.set(dislike, now);
        }
    }
}

impl RenderOnce for LikeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial = self.value.unwrap_or(self.default_value);
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _: &mut Context<LikeState>| {
            LikeState::new(initial)
        });
        let sides = ["like", "dislike"].map(|name| {
            window.use_keyed_state((self.id.clone(), name), cx, |_, cx: &mut Context<Side>| {
                Side::new(cx)
            })
        });

        let now = Instant::now();
        let (controlled, disabled) = (self.value, self.disabled);
        let value = controlled.unwrap_or(state.read(cx).own);
        let total = self
            .count
            .saturating_add((value == Some(LikeValue::Like)) as u64);
        let font = font(FontWeight::MEDIUM, true, window);
        let count_w = count_width([self.count.saturating_add(1) as i64], &font, window);
        let side_frames = [0, 1].map(|i| sides[i].read(cx).frame(disabled, now, window));
        let away = sides[1].read(cx).hovered() && !disabled;

        let dark = page_is_dark(window, cx);
        let (page, ring) = (page_background(window, cx), focus_color(window, cx));
        let (face, animating) = state.update(cx, |s, _| {
            s.show(value, now);
            s.lean
                .animate_to(away as u8 as f32, ms(300), Easing::SPRINGY);
            let t = since(s.voted, now);
            let (count, rolling) = s.count.frame(total as i64, now);
            let face = Face {
                dark,
                page,
                ring,
                tilt: tilt(value, t),
                lean: s.lean.value(now) * -14.0,
                like: (s.like.swing(now), s.like.fill.value(now), s.like.pose),
                dislike: (
                    s.dislike.swing(now),
                    s.dislike.fill.value(now),
                    s.dislike.pose,
                ),
                sparks: (value == Some(LikeValue::Like) && t < VOTE_END).then_some(t),
                count,
                count_w,
                sides: side_frames,
                disabled,
            };
            let animating = t < VOTE_END
                || rolling
                || s.lean.is_animating(now)
                || s.like.fill.is_animating(now)
                || s.dislike.fill.is_animating(now)
                || side_frames.iter().any(|side| side.animating);
            (face, animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let widths = [face.like_width(), DISLIKE_PAD + ICON + PAD];
        let labels = [
            format!("Like, {} likes", grouped(total as i64)),
            "Dislike".to_string(),
        ];
        let handler = self.on_value_change;
        let half = |i: usize, side: LikeValue| {
            let half = div()
                .id(["like", "dislike"][i])
                .role(Role::Button)
                .aria_label(labels[i].clone())
                .aria_toggled(if value == Some(side) {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .flex_none()
                .w(px(widths[i]))
                .h_full()
                .when(disabled, |el| el.cursor_not_allowed());
            let focus = sides[i].read(cx).focus.clone();
            let half = wire(half, &sides[i], &focus, disabled);
            if disabled {
                return half;
            }
            let (state, handler): (Entity<LikeState>, _) = (state.clone(), handler.clone());
            half.on_click(move |_, window, cx| {
                let current = controlled.unwrap_or(state.read(cx).own);
                let next = (current != Some(side)).then_some(side);
                if controlled.is_none() {
                    state.update(cx, |s, cx| {
                        s.own = next;
                        cx.notify();
                    });
                }
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
            })
        };
        let (like, dislike) = (half(0, LikeValue::Like), half(1, LikeValue::Dislike));

        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label("Rate this")
            .relative()
            .flex()
            .flex_none()
            .h(px(HEIGHT))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
                        face.paint(origin, &font, window);
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(like)
            .child(div().flex_none().w(px(1.0)))
            .child(dislike)
    }
}

/// One frame of the pill.
struct Face {
    dark: bool,
    page: Hsla,
    ring: Hsla,
    tilt: f32,
    lean: f32,
    like: (Swing, f32, Pose),
    dislike: (Swing, f32, Pose),
    /// Seconds since the like, while its sparks fly.
    sparks: Option<f32>,
    count: Count,
    count_w: f32,
    sides: [SideFrame; 2],
    disabled: bool,
}

impl Face {
    fn like_width(&self) -> f32 {
        PAD + ICON + GAP + self.count_w + PAD
    }

    fn paint(&self, origin: V2, font: &gpui::Font, window: &mut Window) {
        let split = self.like_width();
        let width = split + 1.0 + DISLIKE_PAD + ICON + PAD;
        let (pill, ink, wash, divider) = if self.dark {
            (
                0x262626,
                0xfafafa,
                (0xffffff, 0.10, 0.18),
                rgb_a(0xffffff, 0.2),
            )
        } else {
            (
                0xe5e5e5,
                0x171717,
                (0x000000, 0.08, 0.14),
                rgb_a(0x000000, 0.15),
            )
        };
        let (pill, ink) = (
            rgb_a(pill, 1.0),
            rgb_a(ink, if self.disabled { 0.5 } else { 1.0 }),
        );
        let at = Affine::translate(origin.0, origin.1)
            .then(Affine::rotate(self.tilt).about((width / 2.0, HEIGHT / 2.0)));

        paint_pill(width, (0.0, width), at, pill, window);
        let halves = [(0.0, split), (split + 1.0, width)];
        for (side, half) in self.sides.iter().zip(halves) {
            if side.focused {
                self.paint_focus(half, width, at, window);
                paint_pill(width, half, at, pill, window);
            }
            paint_pill(width, half, at, side.wash(wash.0, wash.1, wash.2), window);
        }
        let line = [(0.0, 8.0), (1.0, 8.0), (1.0, 28.0), (0.0, 28.0)];
        fill_polygons(
            [line.iter().map(|p| at.apply((split + p.0, p.1))).collect()],
            divider,
            window,
        );

        // The like leans from its feet, and its sparks lean with it.
        let lean = at.then(Affine::rotate(self.lean).about((PAD + ICON / 2.0, ICON_TOP + ICON)));
        paint_thumb((PAD, ICON_TOP), self.like, lean, ink, pill, window);
        if let Some(t) = self.sparks {
            let center = Affine::translate(PAD + ICON / 2.0, ICON_TOP + ICON / 2.0);
            for (i, color) in SPARKS.into_iter().enumerate() {
                let (x, stretch, opacity) = spark(i, t);
                let half = 3.0 * stretch;
                if t < 0.2 || opacity <= 0.0 {
                    continue;
                }
                let ray = lean
                    .then(center)
                    .then(Affine::rotate(-165.0 + i as f32 * 25.0))
                    .then(Affine::translate(x + 3.0, 0.0))
                    .then(Affine::scale(half / 3.0, 1.0));
                let dash: Vec<V2> = crate::star_thief::rounded_outline(6.0, 2.0, 1.0)
                    .into_iter()
                    .map(|p| ray.apply((p.0 - 3.0, p.1 - 1.0)))
                    .collect();
                fill_polygons([dash], rgb_a(color, opacity), window);
            }
        }
        paint_count(
            &self.count,
            font,
            (PAD + ICON + GAP, HEIGHT / 2.0),
            self.count_w,
            ink,
            at,
            window,
        );

        // The dislike is the same thumb upside down.
        let x = split + 1.0 + DISLIKE_PAD;
        let flip = at.then(Affine::scale(1.0, -1.0).about((x, HEIGHT / 2.0)));
        paint_thumb((x, ICON_TOP), self.dislike, flip, ink, pill, window);
    }

    /// `ring-2 ring-offset-2` around one half.
    fn paint_focus(&self, half: V2, width: f32, at: Affine, window: &mut Window) {
        let round = |on: bool| px(if on { RADIUS } else { 0.0 });
        let (left, right) = (round(half.0 <= 0.0), round(half.1 >= width));
        // The ring stays level: the pill only tilts for a moment.
        let bounds = at.bounds((half.0, 0.0), (half.1 - half.0, HEIGHT));
        let radii = Corners {
            top_left: left,
            bottom_left: left,
            top_right: right,
            bottom_right: right,
        };
        for (grow, color) in [(4.0, self.ring), (2.0, self.page)] {
            let grown = |r: gpui::Pixels| if r > px(0.0) { r + px(grow) } else { r };
            window.paint_quad(quad(
                bounds.dilate(px(grow)),
                Corners {
                    top_left: grown(radii.top_left),
                    top_right: grown(radii.top_right),
                    bottom_right: grown(radii.bottom_right),
                    bottom_left: grown(radii.bottom_left),
                },
                color,
                px(0.0),
                transparent_black(),
                Default::default(),
            ));
        }
    }
}

fn paint_thumb(
    corner: V2,
    (swing, fill, pose): (Swing, f32, Pose),
    at: Affine,
    ink: Hsla,
    pill: Hsla,
    window: &mut Window,
) {
    let (hand, cuff) = thumb();
    let pivot = (corner.0 + ICON * 0.2, corner.1 + ICON * 0.9);
    let turn = Affine::translate(0.0, swing.y)
        .then(Affine::scale(swing.scale, swing.scale))
        .then(Affine::rotate(swing.rotate))
        .about(pivot);
    let at = at.then(turn).then(Affine::icon(corner, ICON, 24.0));
    fill_icon(hand, at, ink.opacity(fill), window);
    stroke_icon(hand, at, THUMB_STROKE, ink, window);
    // The cuff stays readable on a filled thumb by turning into a gap.
    let cuff_color = if pose == Pose::On { pill } else { ink };
    stroke_icon(cuff, at, THUMB_STROKE, cuff_color, window);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hit_side_goes_down_and_levels_out() {
        // Counter-clockwise lowers the left side.
        assert!(tilt(Some(LikeValue::Like), 0.3) < -5.0);
        assert!(tilt(Some(LikeValue::Dislike), 0.3) > 5.0);
        assert_eq!(tilt(Some(LikeValue::Like), VOTE_END), 0.0);
        assert_eq!(tilt(None, 0.3), 0.0);
    }

    #[test]
    fn a_dislike_knocks_the_like_up_and_it_lands() {
        let mut thumb = Thumb::new(Pose::Off);
        let now = Instant::now();
        thumb.set(Pose::Knocked, now);
        assert!(thumb.swing(now + ms(360)).y < -8.0);
        assert_eq!(thumb.swing(now + ms(750)), STILL);
    }
}
