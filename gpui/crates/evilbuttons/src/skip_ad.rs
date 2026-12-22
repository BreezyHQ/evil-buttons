//! SkipAdButton: a countdown, a skip, and one more ad.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, Hsla, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Styled, Task, Window, prelude::FluentBuilder,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, wire};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, FocusRing, Glide, HEIGHT, Press, Pressed, RADIUS, Runs, V2, clip_convex,
    fill_polygons, font, paint_pill, paint_text, painted_button, pill_outline, since, svg, text,
};
use crate::star_thief::{EASE_IN, frames, rounded_outline};
use crate::surface::{ms, page_is_dark, rgb_a};

type SkipHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A skip button for a video ad. Every skip but the last starts another ad.
///
/// ```ignore
/// SkipAdButton::new("skip").on_skip(|_, _| println!("finally"))
/// ```
#[derive(IntoElement)]
pub struct SkipAdButton {
    id: ElementId,
    seconds: u32,
    ads: u32,
    label: SharedString,
    wait_label: SharedString,
    more_label: SharedString,
    skipped_label: SharedString,
    reset_after: Option<Duration>,
    disabled: bool,
    on_skip: Option<SkipHandler>,
    on_click: Option<ClickHandler>,
}

impl SkipAdButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            seconds: 5,
            ads: 2,
            label: "Skip ad".into(),
            wait_label: "Skip in".into(),
            more_label: "One more ad".into(),
            skipped_label: "Skipped".into(),
            reset_after: None,
            disabled: false,
            on_skip: None,
            on_click: None,
        }
    }

    /// Seconds to wait before each ad can be skipped. Defaults to 5.
    pub fn seconds(mut self, seconds: u32) -> Self {
        self.seconds = seconds;
        self
    }

    /// How many ads there really are. Defaults to 2.
    pub fn ads(mut self, ads: u32) -> Self {
        self.ads = ads;
        self
    }

    /// Label once the ad can be skipped.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label in front of the countdown.
    pub fn wait_label(mut self, label: impl Into<SharedString>) -> Self {
        self.wait_label = label.into();
        self
    }

    /// Label shown when there is another ad.
    pub fn more_label(mut self, label: impl Into<SharedString>) -> Self {
        self.more_label = label.into();
        self
    }

    /// Label once the last ad is gone.
    pub fn skipped_label(mut self, label: impl Into<SharedString>) -> Self {
        self.skipped_label = label.into();
        self
    }

    /// How long before it starts over. Leave it out to stay skipped.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = Some(reset_after);
        self
    }

    /// Fired when the last ad is skipped.
    pub fn on_skip(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_skip = Some(Rc::new(handler));
        self
    }

    /// Fired on every click, first. Call `window.prevent_default()` to stop the rest.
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
const GAP: f32 = 8.0;
const ICON: f32 = 16.0;
const BAR: f32 = 3.0;

const IN_OUT: Easing = Easing::EASE_IN_OUT;
const OUT: Easing = Easing::EASE_OUT;

/// How long the bad news stays up.
const MORE: Duration = Duration::from_millis(1100);
const SHAKE: f32 = 0.32;
const LEAVE: f32 = 0.42;

/// The skip icon: a triangle and a bar.
fn icon() -> &'static Runs {
    static RUNS: OnceLock<Runs> = OnceLock::new();
    RUNS.get_or_init(|| {
        let mut runs = svg(
            "M5 5.3v13.4c0 .9 1 1.4 1.7.9l9.3-6.7c.6-.4.6-1.4 0-1.8L6.7 4.4C6 3.9 5 4.4 5 5.3Z",
        );
        let bar = rounded_outline(2.6, 15.6, 1.2).into_iter();
        runs.push((bar.map(|p| (p.0 + 17.6, p.1 + 4.2)).collect(), true));
        runs
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Waiting,
    Ready,
    More,
    Skipped,
}

const PHASES: [Phase; 4] = [Phase::Waiting, Phase::Ready, Phase::More, Phase::Skipped];

/// Where the ads are: the phase, which ad is on, and the seconds left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ad {
    phase: Phase,
    number: u32,
    left: u32,
}

impl Ad {
    fn first(seconds: u32) -> Self {
        Self {
            phase: Phase::Waiting,
            number: 1,
            left: seconds,
        }
    }

    /// What happens on its own, and how soon.
    fn next(self, seconds: u32, reset_after: Option<Duration>) -> Option<(Duration, Self)> {
        match self.phase {
            Phase::Waiting => Some((
                ms(1000),
                Self {
                    phase: if self.left <= 1 {
                        Phase::Ready
                    } else {
                        Phase::Waiting
                    },
                    left: self.left.saturating_sub(1),
                    ..self
                },
            )),
            Phase::More => Some((
                MORE,
                Self {
                    phase: Phase::Waiting,
                    number: self.number + 1,
                    left: seconds,
                },
            )),
            Phase::Ready => None,
            Phase::Skipped => reset_after.map(|after| (after, Self::first(seconds))),
        }
    }

    /// A click once it can be skipped: every skip but the last starts another.
    fn skipped(self, ads: u32) -> Self {
        let more = self.number < ads;
        Self {
            phase: if more { Phase::More } else { Phase::Skipped },
            ..self
        }
    }
}

struct SkipState {
    ad: Ad,
    press: Press,
    /// When this ad began, for the yellow bar.
    began: Instant,
    shaken: Option<Instant>,
    skipped: Option<Instant>,
    /// How much of each label shows.
    labels: [Glide; 4],
    icon_opacity: Glide,
    icon_x: Glide,
    task: Option<Task<()>>,
    // Latest props, so timers see current values.
    seconds: u32,
    reset_after: Option<Duration>,
}

impl Pressed for SkipState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl SkipState {
    fn show(&mut self, ad: Ad, cx: &mut Context<Self>) {
        let now = Instant::now();
        if ad.phase == Phase::Waiting && self.ad.phase != Phase::Waiting {
            self.began = now;
        }
        self.ad = ad;
        for (label, phase) in self.labels.iter_mut().zip(PHASES) {
            let (to, duration) = if phase == ad.phase {
                (1.0, 0.2)
            } else {
                (0.0, 0.1)
            };
            label.head_for(to, now, 0.0, Curve::Ease(duration, OUT));
        }
        let quick = Curve::Ease(0.2, IN_OUT);
        if ad.phase == Phase::Skipped {
            self.skipped = Some(now);
            self.icon_opacity
                .head_for(1.0, now, 0.0, Curve::Ease(LEAVE * 0.3, OUT));
        } else {
            if self.skipped.take().is_some() {
                // The icon comes back from where it left.
                self.icon_x = Glide::new(48.0);
                self.icon_x.head_for(0.0, now, 0.0, quick);
            }
            let opacity = if ad.phase == Phase::Ready { 1.0 } else { 0.35 };
            self.icon_opacity.head_for(opacity, now, 0.0, quick);
        }
        self.wait(cx);
        cx.notify();
    }

    /// Waits for whatever happens next on its own.
    fn wait(&mut self, cx: &mut Context<Self>) {
        let next = self.ad.next(self.seconds, self.reset_after);
        self.task = next.map(|(after, _)| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |s, cx| {
                    if let Some((_, next)) = s.ad.next(s.seconds, s.reset_after) {
                        s.show(next, cx);
                    }
                })
                .ok();
            })
        });
    }
}

impl RenderOnce for SkipAdButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<SkipState>| {
                let mut state = SkipState {
                    ad: Ad::first(self.seconds),
                    press: Press::new(
                        0.97,
                        (ms(100), Easing::EASE_OUT),
                        (ms(300), Easing::SPRINGY),
                        cx,
                    ),
                    began: Instant::now(),
                    shaken: None,
                    skipped: None,
                    labels: PHASES.map(|p| Glide::new((p == Phase::Waiting) as u8 as f32)),
                    icon_opacity: Glide::new(0.35),
                    icon_x: Glide::new(0.0),
                    task: None,
                    seconds: self.seconds,
                    reset_after: self.reset_after,
                };
                state.wait(cx);
                state
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let dark = page_is_dark(window, cx);
        let Ad { phase, left, .. } = state.read(cx).ad;
        let plain = font(FontWeight::MEDIUM, false, window);
        let tabular = font(FontWeight::MEDIUM, true, window);
        let line = |label: &SharedString, window: &Window| text(label.clone(), &plain, window);
        let digits = |n: u32, window: &Window| text(n.max(1).to_string().into(), &tabular, window);
        let wait = text(format!("{} ", self.wait_label).into(), &plain, window);
        let count = digits(left, window);
        // Every label shares one cell, sized for the whole countdown, so the
        // width never changes.
        let wait_w = wait.width.as_f32();
        let count_w = (count.width.as_f32()).max(digits(self.seconds, window).width.as_f32());
        let labels = [
            line(&self.label, window),
            line(&self.more_label, window),
            line(&self.skipped_label, window),
        ];
        let cell = labels
            .iter()
            .map(|l| l.width.as_f32())
            .fold(wait_w + count_w, f32::max);
        let width = PAD * 2.0 + cell + GAP + ICON;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.seconds = self.seconds;
            s.reset_after = self.reset_after;
            let seconds = self.seconds.max(1) as f32;
            let played = since(Some(s.began), now) / seconds;
            let shake = since(s.shaken, now);
            let left_for = since(s.skipped, now);
            let face = Face {
                width,
                cell,
                wait: (wait, wait_w),
                count,
                labels,
                shown: s.labels.map(|label| label.value(now)),
                shake: shake_x(shake),
                icon_x: if phase == Phase::Skipped {
                    leave_x(left_for)
                } else {
                    s.icon_x.value(now)
                },
                icon_opacity: s.icon_opacity.value(now),
                bar: matches!(phase, Phase::Waiting | Phase::Ready).then_some(played.min(1.0)),
                scale: s.press.scale(now),
                pill: rgb_a(if dark { 0xfafafa } else { 0x0a0a0a }, 1.0),
                ink: rgb_a(if dark { 0x0a0a0a } else { 0xfafafa }, 1.0),
                focus: ring,
            };
            let animating = (face.bar.is_some() && played < 1.0)
                || shake < SHAKE
                || (phase == Phase::Skipped && left_for < LEAVE)
                || s.press.is_animating(now)
                || s.icon_x.is_animating(now)
                || s.icon_opacity.is_animating(now)
                || s.labels.iter().any(|label| label.is_animating(now));
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(match phase {
            Phase::Waiting => format!("{} {}", self.wait_label, left.max(1)).into(),
            Phase::Ready => self.label,
            Phase::More => self.more_label,
            Phase::Skipped => self.skipped_label,
        });
        let button = wire(button, &state, &focus, disabled)
            .when(phase == Phase::Waiting, |el| el.cursor_not_allowed());
        if disabled {
            return button;
        }
        let (ads, on_click, on_skip) = (self.ads, self.on_click, self.on_skip);
        button.on_click(move |event, window, cx| {
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            let skipped = state.update(cx, |s, cx| {
                match s.ad.phase {
                    Phase::Waiting => s.shaken = Some(Instant::now()),
                    Phase::Ready => s.show(s.ad.skipped(ads), cx),
                    Phase::More | Phase::Skipped => return false,
                }
                cx.notify();
                s.ad.phase == Phase::Skipped
            });
            if skipped && let Some(handler) = &on_skip {
                handler(window, cx);
            }
        })
    }
}

/// An early click shakes the pill.
fn shake_x(t: f32) -> f32 {
    let keys = [
        (0.0, 0.0, IN_OUT),
        (0.2, -5.0, IN_OUT),
        (0.4, 5.0, IN_OUT),
        (0.6, -3.0, IN_OUT),
        (0.8, 3.0, IN_OUT),
        (1.0, 0.0, IN_OUT),
    ];
    frames(t, 0.0, SHAKE, &keys)
}

/// The icon backs up, then leaves through the end of the pill.
fn leave_x(t: f32) -> f32 {
    let keys = [(0.0, 0.0, OUT), (0.3, -5.0, EASE_IN), (1.0, 48.0, EASE_IN)];
    frames(t, 0.0, LEAVE, &keys)
}

/// One frame of the button.
struct Face {
    width: f32,
    /// Width of the cell the labels share.
    cell: f32,
    /// The words before the countdown, and how wide they are.
    wait: (ShapedLine, f32),
    count: ShapedLine,
    labels: [ShapedLine; 3],
    shown: [f32; 4],
    shake: f32,
    icon_x: f32,
    icon_opacity: f32,
    /// How far the ad has played, while it shows.
    bar: Option<f32>,
    scale: f32,
    pill: Hsla,
    ink: Hsla,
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
        let at = at.then(Affine::translate(self.shake, 0.0));
        paint_pill(self.width, (0.0, self.width), at, self.pill, window);

        let left = |w: f32| PAD + (self.cell - w) / 2.0;
        let (wait, wait_w) = &self.wait;
        let count_w = self.count.width.as_f32();
        let x = left(wait_w + count_w);
        let shown = self.shown[0];
        let ink = self.ink.opacity(0.72 * shown);
        let y = middle + 8.0 * (1.0 - shown);
        paint_text(wait, (x, y), ink, at, window);
        paint_text(&self.count, (x + wait_w, y), ink, at, window);
        for (i, (label, shown)) in self.labels.iter().zip(&self.shown[1..]).enumerate() {
            // Without the icon beside it, the last label moves to the middle.
            let shift = if i == 2 { 12.0 * shown } else { 0.0 };
            paint_text(
                label,
                (
                    left(label.width.as_f32()) + shift,
                    middle + 8.0 * (1.0 - shown),
                ),
                self.ink.opacity(*shown),
                at,
                window,
            );
        }

        let hull = pill_outline(self.width, at);
        let corner = (PAD + self.cell + GAP + self.icon_x, (HEIGHT - ICON) / 2.0);
        let grid = at.then(Affine::icon(corner, ICON, 24.0));
        let pieces = icon().iter().map(|(run, _)| {
            let run: Vec<V2> = run.iter().map(|&p| grid.apply(p)).collect();
            clip_convex(&run, &hull)
        });
        fill_polygons(pieces, self.ink.opacity(self.icon_opacity), window);

        // The yellow ad bar. It fills up, then starts all over again.
        if let Some(played) = self.bar {
            let (right, top) = (self.width * played, HEIGHT - BAR);
            let bar = [(0.0, top), (right, top), (right, HEIGHT), (0.0, HEIGHT)];
            let bar = bar.map(|p| at.apply(p));
            fill_polygons([clip_convex(&bar, &hull)], rgb_a(0xffcc00, 1.0), window);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_counts_down_and_then_waits_for_a_click() {
        let mut ad = Ad::first(3);
        for left in [2, 1] {
            ad = ad.next(3, None).unwrap().1;
            assert_eq!((ad.phase, ad.left), (Phase::Waiting, left));
        }
        ad = ad.next(3, None).unwrap().1;
        assert_eq!(ad.phase, Phase::Ready);
        assert_eq!(ad.next(3, None), None);
    }

    #[test]
    fn only_the_last_ad_can_really_be_skipped() {
        let ready = Ad {
            phase: Phase::Ready,
            number: 1,
            left: 0,
        };
        let more = ready.skipped(2);
        assert_eq!(more.phase, Phase::More);
        let (_, second) = more.next(5, None).unwrap();
        assert_eq!((second.number, second.left), (2, 5));
        let last = Ad { number: 2, ..ready }.skipped(2);
        assert_eq!(last.phase, Phase::Skipped);
        assert_eq!(last.next(5, None), None);
        assert_eq!(last.next(5, Some(ms(10))).unwrap().1, Ad::first(5));
    }

    #[test]
    fn the_icon_leaves_the_pill() {
        assert!(leave_x(LEAVE * 0.3) < -4.9);
        assert_eq!(leave_x(LEAVE), 48.0);
    }
}
