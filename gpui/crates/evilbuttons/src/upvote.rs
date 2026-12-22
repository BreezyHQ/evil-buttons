//! UpvoteButton: a vote pill whose arrow shoots out of it and comes back in from
//! the other side while the score rolls.

use gpui::{
    App, Context, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Role, StatefulInteractiveElement, Styled, Toggled, Window, canvas, div,
    prelude::FluentBuilder, px, quad, transparent_black,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::wire;
use crate::motion::{Easing, Instant, Transition};
use crate::social::{
    Affine, Count, Fade, HEIGHT, RADIUS, Roller, Runs, Side, SideFrame, V2, count_width, fill_icon,
    fill_icon_with_edge, focus_color, font, grouped, grown, paint_count, paint_pill, paint_ring,
    since, stroke_icon, svg,
};
use crate::star_thief::{frames, tween};
use crate::surface::{ms, page_background, page_is_dark, rgb_a};

type ChangeHandler = Rc<dyn Fn(Option<Vote>, &mut Window, &mut App)>;

/// Which arrow of an [`UpvoteButton`] is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vote {
    Up,
    Down,
}

impl Vote {
    /// The pill's colour while this vote is on.
    fn color(self) -> u32 {
        match self {
            Self::Up => 0xd93a00,
            Self::Down => 0x6a5cff,
        }
    }
}

/// An up and down vote pill with the score between its arrows.
///
/// ```ignore
/// UpvoteButton::new("vote").score(665).on_vote_change(|vote, _, _| println!("{vote:?}"))
/// ```
#[derive(IntoElement)]
pub struct UpvoteButton {
    id: ElementId,
    score: i64,
    vote: Option<Option<Vote>>,
    default_vote: Option<Vote>,
    disabled: bool,
    on_vote_change: Option<ChangeHandler>,
}

impl UpvoteButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            score: 665,
            vote: None,
            default_vote: None,
            disabled: false,
            on_vote_change: None,
        }
    }

    /// Score before the visitor's own vote. Defaults to 665.
    pub fn score(mut self, score: i64) -> Self {
        self.score = score;
        self
    }

    /// The current vote (controlled). Pass `None` for no vote.
    pub fn vote(mut self, vote: impl Into<Option<Vote>>) -> Self {
        self.vote = Some(vote.into());
        self
    }

    /// The starting vote (uncontrolled).
    pub fn default_vote(mut self, vote: impl Into<Option<Vote>>) -> Self {
        self.default_vote = vote.into();
        self
    }

    /// Fired with the next vote on click. Clicking the same arrow again clears it.
    pub fn on_vote_change(
        mut self,
        handler: impl Fn(Option<Vote>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_vote_change = Some(Rc::new(handler));
        self
    }

    /// Turns both arrows off.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

const ARROW: &str = "M9.2 19.5v-7H5.6c-.9 0-1.3-1-.7-1.7l6.4-6.9c.4-.4 1-.4 1.4 0l6.4 6.9c.6.7.2 1.7-.7 1.7h-3.6v7c0 .6-.4 1-1 1h-3.6c-.6 0-1-.4-1-1Z";
const ICON: f32 = 20.0;
const INSET: f32 = (HEIGHT - ICON) / 2.0;

const OUT: Easing = Easing::EASE_OUT;

/// Every animation a vote starts is over by then.
const VOTE_END: f32 = 0.7;

fn arrow() -> &'static Runs {
    static RUNS: OnceLock<Runs> = OnceLock::new();
    RUNS.get_or_init(|| svg(ARROW))
}

const STROKE: f32 = 1.8;
/// Width of the outline around the white of the arrow: a stroke of 5 behind one
/// of 1.8. They barely overlap, so both can fade together.
const EDGE: f32 = 1.7;

fn edge() -> &'static Runs {
    static RUNS: OnceLock<Runs> = OnceLock::new();
    RUNS.get_or_init(|| grown(arrow(), 2.5 - EDGE / 2.0))
}

/// Lift, vertical stretch and opacity of an arrow that points up.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Flight {
    y: f32,
    stretch: f32,
    opacity: f32,
}

const LANDED: Flight = Flight {
    y: 0.0,
    stretch: 1.0,
    opacity: 1.0,
};

struct Arrow {
    active: bool,
    start: Option<Instant>,
    from: Flight,
    fill: Transition,
}

impl Arrow {
    fn new(active: bool) -> Self {
        Self {
            active,
            start: None,
            from: LANDED,
            fill: Transition::new(active as u8 as f32),
        }
    }

    fn set(&mut self, active: bool, now: Instant) {
        if self.active != active {
            self.from = self.flight(now);
            self.active = active;
            self.start = Some(now);
            self.fill
                .animate_to(active as u8 as f32, ms(150), Easing::STANDARD);
        }
    }

    /// Crouch, shoot out of the pill, then come back in from the other side.
    fn flight(&self, now: Instant) -> Flight {
        let t = since(self.start, now);
        if !self.active {
            let to = |from, to| tween(t, 0.0, 0.15, from, to, Easing::EASE_IN_OUT);
            return Flight {
                y: to(self.from.y, 0.0),
                stretch: to(self.from.stretch, 1.0),
                opacity: to(self.from.opacity, 1.0),
            };
        }
        let keys = |values: [f32; 7]| {
            let times = [0.0, 0.16, 0.38, 0.5, 0.51, 0.84, 1.0];
            let keys: Vec<_> = times
                .into_iter()
                .zip(values)
                .map(|(at, value)| (at, value, OUT))
                .collect();
            frames(t, 0.0, 0.68, &keys)
        };
        Flight {
            y: keys([0.0, 4.0, -28.0, -36.0, 28.0, -2.0, 0.0]),
            stretch: keys([1.0, 0.72, 1.25, 1.2, 1.1, 0.94, 1.0]),
            opacity: keys([1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0]),
        }
    }
}

/// The arrow's kick moves the whole pill.
fn kick(vote: Option<Vote>, t: f32) -> f32 {
    let away = match vote {
        Some(Vote::Up) => -1.0,
        Some(Vote::Down) => 1.0,
        None => return 0.0,
    };
    let keys = [
        (0.0, 0.0, OUT),
        (0.2, -3.0, OUT),
        (0.55, 5.0, OUT),
        (1.0, 0.0, OUT),
    ];
    away * frames(t, 0.08, 0.55, &keys)
}

struct VoteState {
    own: Option<Vote>,
    shown: Option<Vote>,
    voted: Option<Instant>,
    arrows: [Arrow; 2],
    pill: Fade,
    ink: Fade,
    count: Roller,
}

const SIDES: [Vote; 2] = [Vote::Up, Vote::Down];

impl RenderOnce for UpvoteButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial = self.vote.unwrap_or(self.default_vote);
        let dark = page_is_dark(window, cx);
        let colors = |vote: Option<Vote>| match (vote, dark) {
            (Some(vote), _) => (rgb_a(vote.color(), 1.0), rgb_a(0xffffff, 1.0)),
            (None, true) => (rgb_a(0x262626, 1.0), rgb_a(0xfafafa, 1.0)),
            (None, false) => (rgb_a(0xe5e5e5, 1.0), rgb_a(0x171717, 1.0)),
        };
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _: &mut Context<VoteState>| {
            let (pill, ink) = colors(initial);
            VoteState {
                own: initial,
                shown: initial,
                voted: None,
                arrows: SIDES.map(|side| Arrow::new(initial == Some(side))),
                pill: Fade::new(pill),
                ink: Fade::new(ink),
                count: Roller::default(),
            }
        });
        let sides = ["up", "down"].map(|name| {
            window.use_keyed_state((self.id.clone(), name), cx, |_, cx: &mut Context<Side>| {
                Side::new(cx)
            })
        });

        let now = Instant::now();
        let (controlled, disabled) = (self.vote, self.disabled);
        let vote = controlled.unwrap_or(state.read(cx).own);
        let total = self.score.saturating_add(match vote {
            Some(Vote::Up) => 1,
            Some(Vote::Down) => -1,
            None => 0,
        });
        let font = font(FontWeight::SEMIBOLD, true, window);
        let totals = [-1, 0, 1].map(|n| self.score.saturating_add(n));
        let count_w = count_width(totals, &font, window);
        let side_frames = [0, 1].map(|i| sides[i].read(cx).frame(disabled, now, window));

        let page = page_background(window, cx);
        let ring = focus_color(window, cx);
        let (face, animating) = state.update(cx, |s, _| {
            if s.shown != vote {
                s.shown = vote;
                s.voted = Some(now);
                for (arrow, side) in s.arrows.iter_mut().zip(SIDES) {
                    arrow.set(vote == Some(side), now);
                }
            }
            let (pill, ink) = colors(vote);
            s.pill.set(pill, now, ms(250), Easing::STANDARD);
            s.ink.set(ink, now, ms(250), Easing::STANDARD);
            let t = since(s.voted, now);
            let (count, rolling) = s.count.frame(total, now);
            let face = Face {
                dark,
                page,
                ring,
                kick: kick(vote, t),
                pill: s.pill.value(now),
                ink: s.ink.value(now),
                arrows: [0, 1].map(|i| {
                    let arrow = &s.arrows[i];
                    (arrow.flight(now), arrow.fill.value(now), arrow.active)
                }),
                count,
                count_w,
                sides: side_frames,
                disabled,
            };
            let animating = t < VOTE_END
                || rolling
                || s.pill.is_animating(now)
                || s.ink.is_animating(now)
                || s.arrows.iter().any(|a| a.fill.is_animating(now))
                || side_frames.iter().any(|side| side.animating);
            (face, animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let handler = self.on_vote_change;
        let half = |i: usize| {
            let side = SIDES[i];
            let half = div()
                .id(["up", "down"][i])
                .role(Role::Button)
                .aria_label(["Upvote", "Downvote"][i])
                .aria_toggled(if vote == Some(side) {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .flex_none()
                .size(px(HEIGHT))
                .when(disabled, |el| el.cursor_not_allowed());
            let focus = sides[i].read(cx).focus.clone();
            let half = wire(half, &sides[i], &focus, disabled);
            if disabled {
                return half;
            }
            let (state, handler) = (state.clone(), handler.clone());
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
        let (up, down) = (half(0), half(1));

        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(format!("Vote, score {}", grouped(total)))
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
            .child(up)
            .child(div().flex_none().w(px(count_w)))
            .child(down)
    }
}

/// One frame of the pill.
struct Face {
    dark: bool,
    page: Hsla,
    ring: Hsla,
    kick: f32,
    pill: Hsla,
    ink: Hsla,
    arrows: [(Flight, f32, bool); 2],
    count: Count,
    count_w: f32,
    sides: [SideFrame; 2],
    disabled: bool,
}

impl Face {
    fn paint(&self, origin: V2, font: &gpui::Font, window: &mut Window) {
        let width = HEIGHT + self.count_w + HEIGHT;
        let at = Affine::translate(origin.0, origin.1 + self.kick);
        let (wash, hover, active) = if self.dark {
            (0xffffff, 0.14, 0.22)
        } else {
            (0x000000, 0.10, 0.18)
        };
        paint_pill(width, (0.0, width), at, self.pill, window);

        let circles = [0.0, HEIGHT + self.count_w];
        for (side, x) in self.sides.iter().zip(circles) {
            let circle = at.bounds((x, 0.0), (HEIGHT, HEIGHT));
            let mut disc = |color: Hsla| {
                window.paint_quad(quad(
                    circle,
                    px(RADIUS),
                    color,
                    px(0.0),
                    transparent_black(),
                    Default::default(),
                ));
            };
            disc(side.wash(wash, hover, active));
        }
        for (side, x) in self.sides.iter().zip(circles) {
            if side.focused {
                let circle = at.bounds((x, 0.0), (HEIGHT, HEIGHT));
                paint_ring(circle, RADIUS, self.ring, self.page, window);
                // The ring is filled, so the disc goes back on top of it.
                for color in [self.pill, side.wash(wash, hover, active)] {
                    window.paint_quad(quad(
                        circle,
                        px(RADIUS),
                        color,
                        px(0.0),
                        transparent_black(),
                        Default::default(),
                    ));
                }
            }
        }

        paint_count(
            &self.count,
            font,
            (HEIGHT, HEIGHT / 2.0),
            self.count_w,
            self.ink,
            at,
            window,
        );

        let dim = if self.disabled { 0.5 } else { 1.0 };
        for (i, (flight, fill, active)) in self.arrows.iter().enumerate() {
            let center = (circles[i] + HEIGHT / 2.0, HEIGHT / 2.0);
            // The second arrow is the first one turned around.
            let turn = Affine::rotate(180.0 * i as f32);
            let pose = Affine::translate(0.0, flight.y).then(Affine::scale(1.0, flight.stretch));
            let grid = Affine::icon((circles[i] + INSET, INSET), ICON, 24.0);
            let at = at.then(turn.then(pose).about(center)).then(grid);
            let ink = self.ink.opacity(flight.opacity * dim);
            if *active {
                // An outline in the pill's colour: only shows once the arrow is outside it.
                let outline = rgb_a(SIDES[i].color(), flight.opacity * dim);
                stroke_icon(edge(), at, EDGE, outline, window);
            }
            if *fill >= 1.0 {
                fill_icon_with_edge(arrow(), at, STROKE, ink, window);
            } else {
                fill_icon(arrow(), at, ink.opacity(*fill), window);
                stroke_icon(arrow(), at, STROKE, ink, window);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_leaves_upwards_and_returns_from_below() {
        let mut arrow = Arrow::new(false);
        let now = Instant::now();
        arrow.set(true, now);
        let out = arrow.flight(now + ms(258));
        assert!(out.y < -27.0 && out.opacity > 0.99);
        let back = arrow.flight(now + ms(350));
        assert!(back.y > 15.0);
        assert_eq!(arrow.flight(now + ms(700)), LANDED);
    }

    #[test]
    fn the_pill_recoils_against_the_arrow() {
        assert!(kick(Some(Vote::Up), 0.19) > 2.5);
        assert!(kick(Some(Vote::Down), 0.19) < -2.5);
        assert_eq!(kick(Some(Vote::Up), VOTE_END), 0.0);
    }
}
