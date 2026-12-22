//! ClapButton: click or hold to keep clapping, until your hands turn red and
//! hurt.

use gpui::{
    App, AppContext, ClickEvent, Context, ElementId, FontWeight, Hsla, InteractiveElement,
    IntoElement, MouseButton, RenderOnce, ShapedLine, SharedString, StatefulInteractiveElement,
    Task, Window, px, quad, transparent_black,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, Pressable, wire};
use crate::motion::{Duration, Easing, Instant, Transition};
use crate::social::{
    Affine, Curve, Fade, FocusRing, Glide, HEIGHT, Press, RADIUS, Runs, TEXT, V2, count_width,
    fill_icon, fill_polygons, font, grouped, paint_text, painted_button, since, svg, text,
};
use crate::star_thief::{frames, rounded_outline};
use crate::surface::{ms, page_background, page_is_dark, rgb_a};

type ClapHandler = Rc<dyn Fn(u32, &mut Window, &mut App)>;

/// A Medium style clap. Click, or hold to clap on repeat.
///
/// ```ignore
/// ClapButton::new("clap").count(1312).on_clap(|claps, _, _| println!("{claps}"))
/// ```
#[derive(IntoElement)]
pub struct ClapButton {
    id: ElementId,
    count: u64,
    default_claps: u32,
    max: u32,
    sore_label: SharedString,
    disabled: bool,
    on_clap: Option<ClapHandler>,
    on_click: Option<ClickHandler>,
}

impl ClapButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            count: 1312,
            default_claps: 0,
            max: 50,
            sore_label: "Ow.".into(),
            disabled: false,
            on_clap: None,
            on_click: None,
        }
    }

    /// Claps before the visitor's own. Defaults to 1312.
    pub fn count(mut self, count: u64) -> Self {
        self.count = count;
        self
    }

    /// Claps the visitor starts with.
    pub fn default_claps(mut self, claps: u32) -> Self {
        self.default_claps = claps;
        self
    }

    /// Most claps one visitor can give. Defaults to 50.
    pub fn max(mut self, max: u32) -> Self {
        self.max = max;
        self
    }

    /// What the hands say once they can't go on.
    pub fn sore_label(mut self, label: impl Into<SharedString>) -> Self {
        self.sore_label = label.into();
        self
    }

    /// Fired with the visitor's total after every clap.
    pub fn on_clap(mut self, handler: impl Fn(u32, &mut Window, &mut App) + 'static) -> Self {
        self.on_clap = Some(Rc::new(handler));
        self
    }

    /// Fired before a click claps. Call `window.prevent_default()` to stop it.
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

// hands-clapping from Phosphor Icons, MIT License.
const HANDS: &str = "M220.77,83.57,199.59,47a30.14,30.14,0,0,0-41.11-11,30.49,30.49,0,0,0-4.92,3.52L144,23a30.16,30.16,0,0,0-49.55-3.78,30.18,30.18,0,0,0-28.59.8A29.95,29.95,0,0,0,53.08,57.47,29.68,29.68,0,0,0,47.32,60a30,30,0,0,0-11,41l.3.52A30.77,30.77,0,0,0,31,104a30,30,0,0,0-11,41l35.33,61a84.48,84.48,0,0,0,115.12,30.75,83.51,83.51,0,0,0,39.27-51c.39-1.45.73-2.89,1-4.35A84.13,84.13,0,0,0,220.77,83.57ZM167.71,60.45a6,6,0,0,1,11-1.45l21.18,36.57a59.85,59.85,0,0,1,7.34,39A85.15,85.15,0,0,0,201.33,122l-33-57A5.94,5.94,0,0,1,167.71,60.45Zm-55.61-24a6,6,0,0,1,7.38-4.25,6,6,0,0,1,3.65,2.8l22.33,38.55A30.7,30.7,0,0,0,140,76a30.22,30.22,0,0,0-4.9,3.52L112.7,41A6,6,0,0,1,112.1,36.45Zm-37,8a6,6,0,0,1,7.37-4.25A6.05,6.05,0,0,1,86.09,43l3.77,6.58A29.92,29.92,0,0,0,84.34,52a30.39,30.39,0,0,0-4.88,3.5L75.68,49A5.93,5.93,0,0,1,75.08,44.45ZM158.44,216a60.37,60.37,0,0,1-82.23-22L40.88,133a6,6,0,0,1,2.2-8.2A6,6,0,0,1,51.3,127l20.29,35a12,12,0,0,0,20.85-12L57.15,89a6,6,0,0,1,10.41-6L99.42,138a12,12,0,0,0,20.85-12L94.2,81.05h0l0-.05a6,6,0,0,1,10.44-6l36.57,63A12,12,0,0,0,162,126l-12.55-21.61A6,6,0,0,1,160.21,99l20.27,35A60,60,0,0,1,158.44,216Z";
const HANDS_FILLED: &str = "M188.87,65A18,18,0,0,0,157.62,83L133.36,41a18,18,0,0,0-31.22,18L96.4,49A18,18,0,0,0,65.18,67l3.34,5.77A26,26,0,0,0,39.74,111l3,5.2A26,26,0,0,0,23.5,155l35.27,61a80.14,80.14,0,0,0,149.52-39.57A71.92,71.92,0,0,0,210,101.58Zm1.2,127.56A64.12,64.12,0,0,1,72.65,208L37.38,147a10,10,0,0,1,17.34-10L75,172a8,8,0,0,0,13.87-8L53.62,103A10,10,0,0,1,71,93l31.81,55a8,8,0,0,0,13.87-8l-26-45a10,10,0,0,1,17.35-10l36.5,63a8,8,0,0,0,13.87-8l-12.6-21.75A10,10,0,0,1,163.44,109l20.22,35A63.52,63.52,0,0,1,190.07,192.57Z";

/// Hold this long to start clapping on repeat.
const HOLD: Duration = Duration::from_millis(350);
const REPEAT: Duration = Duration::from_millis(120);
/// How long the bubble stays after the last clap.
const BUBBLE: Duration = Duration::from_millis(900);

const GAP: f32 = 2.0;
const PAD_RIGHT: f32 = 10.0;
const ICON: f32 = 22.0;
const CENTER: V2 = (RADIUS, RADIUS);
const BUBBLE_HEIGHT: f32 = 28.0;
/// `text-xs` against the usual `text-sm`.
const SMALL: f32 = 12.0 / TEXT;

const IN_OUT: Easing = Easing::EASE_IN_OUT;
const SHAKE: f32 = 0.4;
const SPARKS_END: f32 = 0.38;

fn hands(filled: bool) -> &'static Runs {
    static RUNS: OnceLock<[Runs; 2]> = OnceLock::new();
    &RUNS.get_or_init(|| [svg(HANDS), svg(HANDS_FILLED)])[filled as usize]
}

/// How the hands move.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Move {
    /// One clap, tilted to one side, over this many seconds.
    Clap { side: f32, length: f32 },
    /// Too sore. They only shake.
    Shake,
}

impl Move {
    fn length(self) -> f32 {
        match self {
            Move::Clap { length, .. } => length,
            Move::Shake => SHAKE,
        }
    }

    /// `(size, turn)` of the hands, `t` seconds in.
    fn pose(self, t: f32) -> V2 {
        match self {
            Move::Clap { side, length } => {
                let size = [
                    (0.0, 1.0, IN_OUT),
                    (0.25, 0.8, IN_OUT),
                    (0.6, 1.2, IN_OUT),
                    (1.0, 1.0, IN_OUT),
                ];
                let turn = [
                    (0.0, 0.0, IN_OUT),
                    (0.5, side * 9.0, IN_OUT),
                    (1.0, 0.0, IN_OUT),
                ];
                (frames(t, 0.0, length, &size), frames(t, 0.0, length, &turn))
            }
            Move::Shake => {
                let turn = [
                    (0.0, 0.0, IN_OUT),
                    (0.2, -14.0, IN_OUT),
                    (0.4, 12.0, IN_OUT),
                    (0.6, -8.0, IN_OUT),
                    (0.8, 5.0, IN_OUT),
                    (1.0, 0.0, IN_OUT),
                ];
                (1.0, frames(t, 0.0, SHAKE, &turn))
            }
        }
    }
}

struct ClapState {
    claps: u32,
    /// The current press has turned into a hold.
    held: bool,
    press: Press,
    /// 0 = rest, 1 = hovered.
    wash: Transition,
    ink: Fade,
    red: Transition,
    moved: Option<(Instant, Move)>,
    clapped: Option<Instant>,
    /// Opacity, then the spring that brings the bubble in: 0 = below, 1 = up.
    bubble: Glide,
    rise: Glide,
    leave: Glide,
    /// What the bubble says.
    says: SharedString,
    holding: Option<Task<()>>,
    fading: Option<Task<()>>,
    // Latest props, so timers see current values.
    max: u32,
    sore_label: SharedString,
    on_clap: Option<ClapHandler>,
}

const RISE: Curve = Curve::Spring(520.0, 26.0);

impl ClapState {
    fn is_sore(&self) -> bool {
        self.claps >= self.max
    }

    /// One clap. Returns the new total, or `None` when the hands are too sore.
    fn clap(&mut self, cx: &mut Context<Self>) -> Option<u32> {
        let now = Instant::now();
        let sore = self.is_sore();
        if sore {
            self.moved = Some((now, Move::Shake));
        } else {
            self.claps += 1;
            self.clapped = Some(now);
            // Quicker while held, so each clap finishes before the next one starts.
            let length = if self.held { REPEAT.as_secs_f32() } else { 0.3 };
            let side = if self.claps % 2 == 1 { -1.0 } else { 1.0 };
            self.moved = Some((now, Move::Clap { side, length }));
        }
        self.says = if self.is_sore() {
            self.sore_label.clone()
        } else {
            format!("+{}", self.claps).into()
        };
        self.show_bubble(now, cx);
        cx.notify();
        (!sore).then_some(self.claps)
    }

    fn show_bubble(&mut self, now: Instant, cx: &mut Context<Self>) {
        if !self.bubble.is_animating(now) && self.bubble.target() == 0.0 {
            // The last one is gone, so a new one pops up from below.
            self.rise = Glide::new(0.0);
            self.leave = Glide::new(0.0);
        }
        self.bubble
            .head_for(1.0, now, 0.0, Curve::Ease(0.14, IN_OUT));
        self.rise.head_for(1.0, now, 0.0, RISE);
        self.leave.head_for(0.0, now, 0.0, RISE);
        self.fading = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(BUBBLE).await;
            this.update(cx, |s, cx| {
                let now = Instant::now();
                s.bubble.head_for(0.0, now, 0.0, Curve::Ease(0.14, IN_OUT));
                s.leave.head_for(1.0, now, 0.0, RISE);
                cx.notify();
            })
            .ok();
        }));
    }

    /// Claps on repeat once the press has lasted long enough.
    fn hold(&mut self, window: &Window, cx: &mut Context<Self>) {
        let handle = window.window_handle();
        self.holding = Some(cx.spawn(async move |this, cx| {
            // Counted from the start, so late timers don't add up.
            let mut next = Instant::now() + HOLD;
            loop {
                let wait = next.saturating_duration_since(Instant::now());
                cx.background_executor().timer(wait).await;
                next += REPEAT;
                let Ok((clapped, on_clap, sore)) = this.update(cx, |s, cx| {
                    s.held = true;
                    (s.clap(cx), s.on_clap.clone(), s.is_sore())
                }) else {
                    return;
                };
                if let (Some(claps), Some(on_clap)) = (clapped, on_clap) {
                    cx.update_window(handle, |_, window, cx| on_clap(claps, window, cx))
                        .ok();
                }
                if sore {
                    return;
                }
            }
        }));
    }
}

impl Pressable for ClapState {
    fn set_hovered(&mut self, hovered: bool) -> bool {
        self.press.hovered = hovered;
        self.wash
            .animate_to(hovered as u8 as f32, ms(200), Easing::STANDARD)
    }
    fn press(&mut self, keyboard: bool, _: &mut Window, _: &mut App) -> bool {
        self.held = false;
        self.press.press(keyboard)
    }
    fn release(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.holding = None;
        self.press.release()
    }
}

/// How red the hands are.
fn soreness(claps: u32, max: u32) -> f32 {
    (claps as f32 / max.max(1) as f32).min(1.0)
}

impl RenderOnce for ClapButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dark = page_is_dark(window, cx);
        let ink = |hovered: bool| {
            let color = match (hovered, dark) {
                (true, true) => 0xfafafa,
                (true, false) => 0x0a0a0a,
                (false, true) => 0xa1a1a1,
                (false, false) => 0x525252,
            };
            rgb_a(color, 1.0)
        };
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<ClapState>| {
                let still = (Duration::ZERO, Easing::Linear);
                ClapState {
                    claps: self.default_claps,
                    held: false,
                    press: Press::new(1.0, still, still, cx),
                    wash: Transition::new(0.0),
                    ink: Fade::new(ink(false)),
                    red: Transition::new(soreness(self.default_claps, self.max)),
                    moved: None,
                    clapped: None,
                    bubble: Glide::new(0.0),
                    rise: Glide::new(0.0),
                    leave: Glide::new(0.0),
                    says: SharedString::default(),
                    holding: None,
                    fading: None,
                    max: self.max,
                    sore_label: SharedString::default(),
                    on_clap: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let count_font = font(FontWeight::MEDIUM, true, window);
        let total = self.count.saturating_add(state.read(cx).claps as u64) as i64;
        let most = self.count.saturating_add(self.max as u64) as i64;
        // Room for the last clap, so the width never changes.
        let count = text(grouped(total).into(), &count_font, window);
        let count_w = count_width([most], &count_font, window).max(count.width.as_f32());
        let width = HEIGHT + GAP + count_w + PAD_RIGHT;

        let bubble_font = font(FontWeight::SEMIBOLD, true, window);
        let says = text(state.read(cx).says.clone(), &bubble_font, window);
        let (page, front) = (
            page_background(window, cx),
            rgb_a(if dark { 0xfafafa } else { 0x0a0a0a }, 1.0),
        );
        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.max = self.max;
            s.sore_label = self.sore_label;
            s.on_clap = self.on_clap;
            let red = soreness(s.claps, s.max);
            s.red.animate_to(red, ms(200), Easing::STANDARD);
            let hovered = s.press.hovered && !disabled;
            s.ink.set(ink(hovered), now, ms(200), Easing::STANDARD);
            let sparks = since(s.clapped, now);
            let (pose, moving) = match s.moved {
                Some((start, how)) => {
                    let t = since(Some(start), now);
                    (how.pose(t), t < how.length())
                }
                None => ((1.0, 0.0), false),
            };
            let bubble = Bubble {
                says,
                opacity: s.bubble.value(now),
                y: 10.0 * (1.0 - s.rise.value(now)) - 14.0 * s.leave.value(now),
                scale: 0.6 + 0.4 * s.rise.value(now),
                colors: if s.is_sore() {
                    (rgb_a(0xe7000b, 1.0), rgb_a(0xffffff, 1.0))
                } else {
                    (front, page)
                },
            };
            let face = Face {
                width,
                count,
                count_w,
                clapped: s.claps > 0,
                red: s.red.value(now),
                pose,
                sparks,
                wash: rgb_a(
                    if dark { 0xffffff } else { 0x000000 },
                    if disabled { 0.0 } else { s.wash.value(now) } * if dark { 0.10 } else { 0.06 },
                ),
                ink: s.ink.value(now),
                bubble,
                focus: ring,
            };
            let bubbling =
                s.bubble.is_animating(now) || (s.bubble.target() > 0.0 && s.rise.is_animating(now));
            let animating = moving
                || sparks < SPARKS_END
                || bubbling
                || s.wash.is_animating(now)
                || s.ink.is_animating(now)
                || s.red.is_animating(now);
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(format!("Clap, {} claps", grouped(total)));
        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let holder = state.clone();
        let on_click = self.on_click;
        button
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                holder.update(cx, |s, cx| s.hold(window, cx));
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
                if window.default_prevented() {
                    return;
                }
                // The click that ends a hold isn't another clap.
                let keyboard = matches!(event, ClickEvent::Keyboard(_));
                let (clapped, on_clap) = state.update(cx, |s, cx| {
                    if keyboard {
                        s.held = false;
                    }
                    let clapped = if s.held { None } else { s.clap(cx) };
                    (clapped, s.on_clap.clone())
                });
                if let (Some(claps), Some(on_clap)) = (clapped, on_clap) {
                    on_clap(claps, window, cx);
                }
            })
    }
}

/// `+3`, or what sore hands say.
struct Bubble {
    says: ShapedLine,
    opacity: f32,
    y: f32,
    scale: f32,
    /// Face and text.
    colors: (Hsla, Hsla),
}

/// One frame of the button.
struct Face {
    width: f32,
    count: ShapedLine,
    count_w: f32,
    clapped: bool,
    red: f32,
    /// Size and turn of the hands.
    pose: V2,
    /// Seconds since the last clap that counted.
    sparks: f32,
    wash: Hsla,
    ink: Hsla,
    bubble: Bubble,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let at = Affine::translate(origin.0, origin.1);
        if let Some(focus) = self.focus {
            focus.paint(self.width, RADIUS, at, window);
        }
        if self.wash.a > 0.0 {
            window.paint_quad(quad(
                at.bounds((0.0, 0.0), (HEIGHT, HEIGHT)),
                px(RADIUS),
                self.wash,
                px(0.0),
                transparent_black(),
                Default::default(),
            ));
        }
        paint_text(
            &self.count,
            (
                HEIGHT + GAP + (self.count_w - self.count.width.as_f32()) / 2.0,
                HEIGHT / 2.0,
            ),
            self.ink,
            at,
            window,
        );

        // The hands get redder with every clap.
        let (size, turn) = self.pose;
        let pose = Affine::scale(size, size).then(Affine::rotate(turn));
        let corner = (CENTER.0 - ICON / 2.0, CENTER.1 - ICON / 2.0);
        let grid = at
            .then(pose.about(CENTER))
            .then(Affine::icon(corner, ICON, 256.0));
        fill_icon(hands(self.clapped), grid, self.ink, window);
        fill_icon(hands(true), grid, rgb_a(0xfb2c36, self.red), window);

        self.paint_sparks(at, window);
        self.paint_bubble(at, window);
    }

    fn paint_sparks(&self, at: Affine, window: &mut Window) {
        if self.sparks >= SPARKS_END {
            return;
        }
        for (i, angle) in [-150.0, -118.0, -90.0, -62.0, -30.0]
            .into_iter()
            .enumerate()
        {
            let (x, stretch, opacity) = spark(self.sparks, i);
            let at = at
                .then(Affine::translate(CENTER.0, CENTER.1))
                .then(Affine::rotate(angle))
                .then(Affine::translate(x, -1.0))
                .then(Affine::scale(stretch, 1.0).about((2.5, 1.0)));
            if stretch > 0.01 {
                let outline = rounded_outline(5.0, 2.0, 1.0);
                let outline = outline.into_iter().map(|p| at.apply(p)).collect();
                fill_polygons([outline], self.ink.opacity(opacity), window);
            }
        }
    }

    fn paint_bubble(&self, at: Affine, window: &mut Window) {
        let bubble = &self.bubble;
        if bubble.opacity <= 0.0 {
            return;
        }
        let text_w = bubble.says.width.as_f32() * SMALL;
        let width = (text_w + 16.0).max(BUBBLE_HEIGHT);
        let middle = BUBBLE_HEIGHT / 2.0;
        let at = at
            .then(Affine::translate(
                CENTER.0 - width / 2.0,
                -8.0 - BUBBLE_HEIGHT + bubble.y,
            ))
            .then(Affine::scale(bubble.scale, bubble.scale).about((width / 2.0, middle)));
        let (face, ink) = bubble.colors;
        window.paint_quad(quad(
            at.bounds((0.0, 0.0), (width, BUBBLE_HEIGHT)),
            px(middle * bubble.scale),
            face.opacity(bubble.opacity),
            px(0.0),
            transparent_black(),
            Default::default(),
        ));
        let small = at
            .then(Affine::translate((width - text_w) / 2.0, middle))
            .then(Affine::scale(SMALL, SMALL));
        paint_text(
            &bubble.says,
            (0.0, 0.0),
            ink.opacity(bubble.opacity),
            small,
            window,
        );
    }
}

/// `(distance, length, opacity)` of one spark, `t` seconds after a clap.
fn spark(t: f32, i: usize) -> (f32, f32, f32) {
    let ease = Easing::EASE_OUT;
    let keys = |values: [f32; 3]| {
        let keys = [0, 1, 2].map(|k| (k as f32 / 2.0, values[k], ease));
        frames(t, 0.06, 0.32, &keys)
    };
    let far = if i % 2 == 1 { 20.0 } else { 17.0 };
    (
        12.0 + (far - 12.0) * ease.apply((t - 0.06) / 0.32),
        keys([0.0, 1.2, 0.0]),
        keys([1.0, 1.0, 0.0]),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_come_back_to_rest() {
        let clap = Move::Clap {
            side: -1.0,
            length: 0.3,
        };
        assert_eq!(clap.pose(0.3), (1.0, 0.0));
        assert!((clap.pose(0.15).1 + 9.0).abs() < 1e-3);
        assert_eq!(Move::Shake.pose(SHAKE), (1.0, 0.0));
    }

    #[test]
    fn hands_are_fully_red_at_the_maximum() {
        assert_eq!(soreness(0, 50), 0.0);
        assert_eq!(soreness(25, 50), 0.5);
        assert_eq!(soreness(60, 50), 1.0);
        assert_eq!(soreness(0, 0), 0.0);
    }
}
