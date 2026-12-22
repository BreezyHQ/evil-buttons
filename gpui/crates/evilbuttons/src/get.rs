//! GetButton: the pill folds into a progress ring that almost finishes, slips
//! back, and then opens up again.

use gpui::{
    App, AppContext, ClickEvent, Context, ElementId, FontWeight, Hsla, IntoElement, RenderOnce,
    ShapedLine, SharedString, StatefulInteractiveElement, Task, Window,
};
use std::rc::Rc;

use crate::interaction::{ClickHandler, wire};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, FocusRing, Glide, HEIGHT, Press, Pressed, RADIUS, V2, fill_polygons, font,
    paint_pill, paint_text, painted_button, since, stroke_icon, text,
};
use crate::star_thief::{frames, rounded_outline};
use crate::surface::{ms, page_is_dark, rgb_a};

type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// An App Store style download button.
///
/// ```ignore
/// GetButton::new("get")
///     .on_ready(|_, _| println!("downloaded"))
///     .on_open(|_, _| println!("open"))
/// ```
#[derive(IntoElement)]
pub struct GetButton {
    id: ElementId,
    label: SharedString,
    open_label: SharedString,
    progress: Option<f32>,
    duration: Duration,
    reset_after: Option<Duration>,
    disabled: bool,
    on_get: Option<Handler>,
    on_cancel: Option<Handler>,
    on_ready: Option<Handler>,
    on_open: Option<Handler>,
    on_click: Option<ClickHandler>,
}

impl GetButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "GET".into(),
            open_label: "OPEN".into(),
            progress: None,
            duration: ms(3200),
            reset_after: None,
            disabled: false,
            on_get: None,
            on_cancel: None,
            on_ready: None,
            on_open: None,
            on_click: None,
        }
    }

    /// Label before the download.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label once it has finished.
    pub fn open_label(mut self, label: impl Into<SharedString>) -> Self {
        self.open_label = label.into();
        self
    }

    /// Real progress from 0 to 1. Leave it out to play a pretend download.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress);
        self
    }

    /// Length of the pretend download. Defaults to 3200ms.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// How long before it goes back to the start. Leave it out to stay on `open_label`.
    pub fn reset_after(mut self, reset_after: Duration) -> Self {
        self.reset_after = Some(reset_after);
        self
    }

    /// Fired when the download starts.
    pub fn on_get(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_get = Some(Rc::new(handler));
        self
    }

    /// Fired when a click cancels the download.
    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Fired when the download has finished.
    pub fn on_ready(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_ready = Some(Rc::new(handler));
        self
    }

    /// Fired on click once it has finished.
    pub fn on_open(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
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

const PAD: f32 = 20.0;
const MIN_WIDTH: f32 = 80.0;
const RING: f32 = 15.5;
const RING_STROKE: f32 = 3.0;

const IN_OUT: Easing = Easing::EASE_IN_OUT;
/// `cubic-bezier(0.32, 0.72, 0, 1)`, how the pill folds.
const FOLD: Curve = Curve::Ease(0.4, Easing::CubicBezier(0.32, 0.72, 0.0, 1.0));
/// How long the ring takes to catch up with real progress.
const CATCH_UP: f32 = 0.25;

/// Almost there, a long think, and then it slips back before finishing.
fn pretend(share: f32) -> f32 {
    let keys = [
        (0.0, 0.0, IN_OUT),
        (0.16, 0.34, IN_OUT),
        (0.3, 0.4, IN_OUT),
        (0.5, 0.92, IN_OUT),
        (0.66, 0.92, IN_OUT),
        (0.74, 0.64, IN_OUT),
        (0.84, 0.66, IN_OUT),
        (1.0, 1.0, IN_OUT),
    ];
    frames(share, 0.0, 1.0, &keys)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Loading,
    Ready,
}

struct GetState {
    phase: Phase,
    press: Press,
    /// 0 = pill, 1 = folded into the ring.
    fold: Glide,
    ring: Glide,
    /// How much of each label shows.
    labels: [Glide; 2],
    /// The pretend download: when it began and how long it takes.
    download: (Option<Instant>, f32),
    /// The ring's way to the last real progress.
    real: Glide,
    task: Option<Task<()>>,
    // Latest props, so timers see current values.
    reset_after: Option<Duration>,
    on_ready: Option<Handler>,
}

impl Pressed for GetState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl GetState {
    fn enter(&mut self, phase: Phase) {
        let now = Instant::now();
        self.phase = phase;
        self.task = None;
        let loading = phase == Phase::Loading;
        let on = loading as u8 as f32;
        self.fold.head_for(on, now, 0.0, FOLD);
        self.ring
            .head_for(on, now, 0.16 * on, Curve::Ease(0.2, IN_OUT));
        for (label, shown_in) in self.labels.iter_mut().zip([Phase::Idle, Phase::Ready]) {
            if phase == shown_in {
                label.head_for(1.0, now, 0.12, Curve::Spring(420.0, 22.0));
            } else {
                label.head_for(0.0, now, 0.0, Curve::Ease(0.12, IN_OUT));
            }
        }
    }

    fn start(&mut self, pretend: Option<Duration>, window: &Window, cx: &mut Context<Self>) {
        self.enter(Phase::Loading);
        self.real = Glide::new(0.0);
        self.download = (None, 0.0);
        if let Some(duration) = pretend {
            self.download = (Some(Instant::now()), duration.as_secs_f32());
            self.finish_in(duration, window, cx);
        }
    }

    /// Follows real progress. The download ends once the ring has caught up with 1.
    fn follow(&mut self, progress: f32, now: Instant, window: &Window, cx: &mut Context<Self>) {
        let progress = progress.clamp(0.0, 1.0);
        if self.phase != Phase::Loading || self.real.target() == progress {
            return;
        }
        let ease = Curve::Ease(CATCH_UP, Easing::EASE_OUT);
        self.real.head_for(progress, now, 0.0, ease);
        self.task = None;
        if progress >= 1.0 {
            self.finish_in(Duration::from_secs_f32(CATCH_UP), window, cx);
        }
    }

    fn finish_in(&mut self, wait: Duration, window: &Window, cx: &mut Context<Self>) {
        let handle = window.window_handle();
        self.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let Ok(on_ready) = this.update(cx, |s, cx| {
                s.finish(cx);
                s.on_ready.clone()
            }) else {
                return;
            };
            if let Some(on_ready) = on_ready {
                cx.update_window(handle, |_, window, cx| on_ready(window, cx))
                    .ok();
            }
        }));
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        self.enter(Phase::Ready);
        if let Some(reset_after) = self.reset_after {
            self.task = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(reset_after).await;
                this.update(cx, |s, cx| {
                    s.enter(Phase::Idle);
                    cx.notify();
                })
                .ok();
            }));
        }
        cx.notify();
    }

    fn progress(&self, now: Instant) -> f32 {
        match self.download {
            (Some(start), length) => pretend(since(Some(start), now) / length.max(1e-3)),
            (None, _) => self.real.value(now),
        }
    }
}

impl RenderOnce for GetButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<GetState>| {
            GetState {
                phase: Phase::Idle,
                press: Press::new(
                    0.95,
                    (ms(100), Easing::EASE_OUT),
                    (ms(300), Easing::SPRINGY),
                    cx,
                ),
                fold: Glide::new(0.0),
                ring: Glide::new(0.0),
                labels: [Glide::new(1.0), Glide::new(0.0)],
                download: (None, 0.0),
                real: Glide::new(0.0),
                task: None,
                reset_after: None,
                on_ready: None,
            }
        });

        let now = Instant::now();
        let disabled = self.disabled;
        let dark = page_is_dark(window, cx);
        let font = font(FontWeight::BOLD, false, window);
        let labels = [self.label.clone(), self.open_label.clone()].map(|s| text(s, &font, window));
        // Both labels share one cell, so the width never changes.
        let widest = labels.iter().map(|l| l.width.as_f32()).fold(0.0, f32::max);
        let width = (widest + PAD * 2.0).max(MIN_WIDTH);

        let focus_ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, cx| {
            s.reset_after = self.reset_after;
            s.on_ready = self.on_ready.clone();
            if let Some(progress) = self.progress {
                s.follow(progress, now, window, cx);
            }
            let hovered = s.press.hovered && !disabled;
            let face = Face {
                width,
                labels,
                shown: s.labels.map(|label| label.value(now)),
                fold: s.fold.value(now),
                ring: s.ring.value(now),
                progress: s.progress(now),
                scale: s.press.scale(now),
                pill: rgb_a(
                    match (dark, hovered) {
                        (true, true) => 0x404040,
                        (true, false) => 0x262626,
                        (false, true) => 0xd4d4d4,
                        (false, false) => 0xe5e5e5,
                    },
                    1.0,
                ),
                track: rgb_a(if dark { 0x404040 } else { 0xd4d4d4 }, 1.0),
                ink: rgb_a(if dark { 0x5ab0ff } else { 0x005bd3 }, 1.0),
                focus: focus_ring,
            };
            let animating = (s.phase == Phase::Loading && s.download.0.is_some())
                || s.press.is_animating(now)
                || [s.fold, s.ring, s.real, s.labels[0], s.labels[1]]
                    .iter()
                    .any(|glide| glide.is_animating(now));
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let phase = state.read(cx).phase;
        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(match phase {
            Phase::Idle => self.label,
            Phase::Loading => "Cancel download".into(),
            Phase::Ready => self.open_label,
        });
        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let pretend = self.progress.is_none().then_some(self.duration);
        let (on_click, on_get) = (self.on_click, self.on_get);
        let (on_cancel, on_open) = (self.on_cancel, self.on_open);
        button.on_click(move |event, window, cx| {
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            let handler = state.update(cx, |s, cx| {
                cx.notify();
                match s.phase {
                    Phase::Idle => {
                        s.start(pretend, window, cx);
                        &on_get
                    }
                    Phase::Loading => {
                        s.enter(Phase::Idle);
                        &on_cancel
                    }
                    Phase::Ready => &on_open,
                }
            });
            if let Some(handler) = handler {
                handler(window, cx);
            }
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    labels: [ShapedLine; 2],
    shown: [f32; 2],
    fold: f32,
    ring: f32,
    progress: f32,
    scale: f32,
    pill: Hsla,
    track: Hsla,
    ink: Hsla,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let center = (self.width / 2.0, HEIGHT / 2.0);
        let at = Affine::translate(origin.0, origin.1)
            .then(Affine::scale(self.scale, self.scale).about(center));
        if let Some(focus) = self.focus {
            focus.paint(self.width, RADIUS, at, window);
        }

        // The pill folds into the ring. The button itself never changes size.
        let inset = (self.width / 2.0 - RADIUS) * self.fold;
        paint_pill(
            self.width - inset * 2.0,
            (0.0, self.width - inset * 2.0),
            at.then(Affine::translate(inset, 0.0)),
            self.pill.opacity(1.0 - self.fold),
            window,
        );

        if self.ring > 0.0 {
            let size = 0.8 + 0.2 * self.ring;
            let at = at
                .then(Affine::translate(center.0, center.1))
                .then(Affine::scale(size, size));
            let track = vec![(arc(1.0), true)];
            stroke_icon(
                &track,
                at,
                RING_STROKE,
                self.track.opacity(self.ring),
                window,
            );
            let done = vec![(arc(self.progress), self.progress >= 1.0)];
            let ink = self.ink.opacity(self.ring);
            stroke_icon(&done, at, RING_STROKE, ink, window);
            let stop = rounded_outline(9.0, 9.0, 2.0)
                .into_iter()
                .map(|p| at.apply((p.0 - 4.5, p.1 - 4.5)))
                .collect();
            fill_polygons([stop], ink, window);
        }

        for (label, shown) in self.labels.iter().zip(self.shown) {
            if shown > 0.0 {
                let size = 0.7 + 0.3 * shown;
                paint_text(
                    label,
                    ((self.width - label.width.as_f32()) / 2.0, center.1),
                    self.ink.opacity(shown.min(1.0)),
                    at.then(Affine::scale(size, size).about(center)),
                    window,
                );
            }
        }
    }
}

/// The first `share` of the ring, clockwise from the top. Never quite empty:
/// its round cap shows as a dot at 0, like in the browser.
fn arc(share: f32) -> Vec<V2> {
    const STEPS: usize = 72;
    let share = share.clamp(0.002, 1.0);
    let steps = (STEPS as f32 * share).ceil() as usize;
    (0..=steps)
        .map(|i| {
            let (sin, cos) = (std::f32::consts::TAU * share * i as f32 / steps as f32).sin_cos();
            (RING * sin, -RING * cos)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_download_slips_back_before_it_finishes() {
        assert_eq!(pretend(0.0), 0.0);
        assert!((pretend(0.6) - 0.92).abs() < 1e-4);
        assert!(pretend(0.75) < 0.65);
        assert_eq!(pretend(1.0), 1.0);
    }

    #[test]
    fn the_ring_runs_clockwise_from_the_top() {
        let quarter = arc(0.25);
        assert_eq!(quarter[0], (0.0, -RING));
        let end = quarter[quarter.len() - 1];
        assert!((end.0 - RING).abs() < 1e-3 && end.1.abs() < 1e-3);
        assert!(arc(0.0).len() >= 2);
    }
}
