//! PossessedButton: a perfectly normal label until you hover. Then the letters
//! drift, one hangs upside down, and a click turns the whole thing backwards.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, IntoElement, RenderOnce, ShapedLine,
    SharedString, StatefulInteractiveElement, Task, Window, linear_color_stop, linear_gradient, px,
};
use std::rc::Rc;

use crate::interaction::{ClickHandler, wire};
use crate::letters::{paint_letters, spread};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, Fade, FocusRing, Glide, HEIGHT, Near, Press, Pressed, V2, fill_rounded, font,
    painted_button, since, spring_at, text,
};
use crate::star_thief::{frames, tween};
use crate::surface::{PressFrame, ms, page_is_dark, paint_graded_surface, rgb_a};

/// A button with something living in its label.
///
/// ```ignore
/// PossessedButton::new("normal").on_click(|_, _, _| println!("it heard you"))
/// ```
#[derive(IntoElement)]
pub struct PossessedButton {
    id: ElementId,
    label: SharedString,
    hold_for: Duration,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl PossessedButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Perfectly normal".into(),
            hold_for: Duration::from_millis(1100),
            disabled: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// How long the label stays backwards after a click.
    pub fn hold_for(mut self, hold_for: Duration) -> Self {
        self.hold_for = hold_for;
        self
    }

    /// Fired on click. Call `window.prevent_default()` to keep the label straight.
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
const IN_OUT: Easing = Easing::EASE_IN_OUT;
/// How long the letters take to swap places.
const TURN: f32 = 0.5;
const TURNING: Easing = Easing::CubicBezier(0.5, 0.0, 0.2, 1.0);
/// The letters have swung back by then.
const CALM: f32 = 0.6;

/// The same scatter for the same letter every time, from -1 to 1.
fn scatter(seed: usize) -> f32 {
    let value = (seed as f64 * 127.1 + 11.7).sin() * 43758.5453;
    ((value - value.floor()) * 2.0 - 1.0) as f32
}

/// The letter that hangs upside down. Letters like "o" and "l" wouldn't show it.
fn hanging(label: &str) -> Option<usize> {
    let count = label.chars().count() as f32;
    label.chars().enumerate().position(|(i, letter)| {
        i as f32 >= count / 2.0 - 1.0
            && !letter.is_whitespace()
            && !"ilosxzHINOSXZ0".contains(letter)
    })
}

/// Where a letter is, away from its place in the label.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Pose {
    x: f32,
    y: f32,
    turn: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mood {
    Calm,
    Haunted,
    /// Backwards.
    Turned,
}

/// Letter `i` of a label, `t` seconds after its mood changed. `from` is where it
/// was then, and `swap` where it goes to spell the label backwards.
fn pose(mood: Mood, i: usize, swap: f32, from: Pose, t: f32) -> Pose {
    let (a, b) = (scatter(i + 1), scatter(i + 40));
    match mood {
        Mood::Calm => {
            let left = 1.0 - spring_at(t, 420.0, 22.0);
            Pose {
                x: from.x * left,
                y: from.y * left,
                turn: from.turn * left,
            }
        }
        Mood::Haunted => {
            let sway = |duration: f32, out: f32, back: f32| {
                let keys = [
                    (0.0, 0.0, IN_OUT),
                    (1.0 / 3.0, out, IN_OUT),
                    (2.0 / 3.0, back, IN_OUT),
                    (1.0, 0.0, IN_OUT),
                ];
                frames(t % duration, 0.0, duration, &keys)
            };
            Pose {
                x: tween(t, 0.0, 0.35, from.x, 0.0, IN_OUT),
                y: sway(2.2 + a * 0.5, a * 2.6, b * 2.2),
                turn: sway(2.6 + b * 0.5, b * 11.0, a * 9.0),
            }
        }
        Mood::Turned => {
            let round = if a > 0.0 { 360.0 } else { -360.0 };
            let hop = [
                (0.0, from.y, TURNING),
                (0.5, a * 12.0, TURNING),
                (1.0, 0.0, TURNING),
            ];
            Pose {
                x: tween(t, 0.0, TURN, from.x, swap, TURNING),
                y: frames(t, 0.0, TURN, &hop),
                turn: tween(t, 0.0, TURN, from.turn, round, TURNING),
            }
        }
    }
}

struct PossessedState {
    press: Press,
    mood: Mood,
    since: Option<Instant>,
    from: Vec<Pose>,
    /// Where each letter goes to spell the label backwards.
    swaps: Vec<f32>,
    haunted: Near,
    turned: bool,
    /// The hanging letter's turn.
    hang: Glide,
    blood: Glide,
    ink: Option<Fade>,
    task: Option<Task<()>>,
}

impl Pressed for PossessedState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl PossessedState {
    fn poses(&self, now: Instant) -> Vec<Pose> {
        let t = since(self.since, now);
        self.swaps
            .iter()
            .enumerate()
            .map(|(i, &swap)| {
                let from = self.from.get(i).copied().unwrap_or_default();
                pose(self.mood, i, swap, from, t)
            })
            .collect()
    }

    /// Lets the letters follow what is going on now.
    fn settle(&mut self, haunted: bool, now: Instant) {
        let mood = match (self.turned, haunted) {
            (true, _) => Mood::Turned,
            (_, true) => Mood::Haunted,
            _ => Mood::Calm,
        };
        if mood != self.mood {
            self.from = self.poses(now);
            self.mood = mood;
            self.since = Some(now);
        }
        let hang = if mood == Mood::Haunted { 180.0 } else { 0.0 };
        self.hang
            .head_for(hang, now, 0.0, Curve::Ease(0.5, Easing::STANDARD));
        let (blood, duration) = if self.turned {
            (1.0, 0.18)
        } else {
            (0.0, 0.45)
        };
        self.blood
            .head_for(blood, now, 0.0, Curve::Ease(duration, IN_OUT));
    }

    fn turn(&mut self, hold_for: Duration, cx: &mut Context<Self>) {
        self.turned = true;
        self.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(hold_for).await;
            this.update(cx, |s, cx| {
                s.turned = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl RenderOnce for PossessedButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            self.id.clone(),
            cx,
            |_, cx: &mut Context<PossessedState>| PossessedState {
                press: Press::new(
                    0.97,
                    (ms(100), Easing::EASE_OUT),
                    (ms(300), Easing::SPRINGY),
                    cx,
                ),
                mood: Mood::Calm,
                since: None,
                from: Vec::new(),
                swaps: Vec::new(),
                haunted: Near::default(),
                turned: false,
                hang: Glide::new(0.0),
                blood: Glide::new(0.0),
                ink: None,
                task: None,
            },
        );

        let now = Instant::now();
        let disabled = self.disabled;
        // Dark graded surface on light pages, light on dark ones.
        let light = page_is_dark(window, cx);
        let font = font(FontWeight::MEDIUM, false, window);
        // Every letter moves on its own.
        let letters = self.label.chars();
        let letters = letters.map(|c| text(c.to_string().into(), &font, window));
        let (letters, word) = spread(letters.collect(), 0.0);
        let width = PAD * 2.0 + word;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            s.swaps = letters
                .iter()
                .map(|(line, left)| word - left * 2.0 - line.width.as_f32())
                .collect();
            // It wakes up when the cursor or keyboard focus gets there.
            let near = !disabled && s.press.hovered;
            let haunted = s.haunted.update(near, ring.is_some());
            s.settle(haunted, now);
            let surface = PressFrame {
                scale: s.press.scale(now),
                brightness: 1.0,
                light,
                animating: s.press.is_animating(now),
            };
            let plain = surface.text();
            let ink = s.ink.get_or_insert(Fade::new(plain));
            let target = if s.turned {
                rgb_a(0xffffff, 1.0)
            } else {
                plain
            };
            ink.set(target, now, ms(200), Easing::STANDARD);
            let t = since(s.since, now);
            let animating = match s.mood {
                Mood::Calm => t < CALM,
                Mood::Haunted => true,
                Mood::Turned => t < TURN,
            } || surface.animating
                || s.hang.is_animating(now)
                || s.blood.is_animating(now)
                || ink.is_animating(now);
            let ink = ink.value(now);
            let still = s.mood == Mood::Calm && t >= CALM;
            let face = Face {
                width,
                letters,
                poses: if still {
                    vec![Pose::default(); s.swaps.len()]
                } else {
                    s.poses(now)
                },
                hanging: hanging(&self.label),
                hang: s.hang.value(now),
                blood: s.blood.value(now),
                ink,
                surface,
                focus: ring,
            };
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let button = painted_button(self.id, width, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(self.label);
        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let (on_click, hold_for) = (self.on_click, self.hold_for);
        button.on_click(move |event, window, cx| {
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if !window.default_prevented() {
                state.update(cx, |s, cx| s.turn(hold_for, cx));
            }
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    /// Each letter and its left edge in the label.
    letters: Vec<(ShapedLine, f32)>,
    poses: Vec<Pose>,
    hanging: Option<usize>,
    hang: f32,
    blood: f32,
    ink: gpui::Hsla,
    surface: PressFrame,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let page = Affine::translate(origin.0, origin.1);
        let scale = self.surface.scale;
        let at = page.then(Affine::scale(scale, scale).about((self.width / 2.0, MIDDLE)));
        if let Some(focus) = self.focus {
            focus.paint(self.width, CORNER, at, window);
        }
        paint_graded_surface(
            page.bounds((0.0, 0.0), (self.width, HEIGHT)),
            self.surface,
            px(CORNER),
            window,
        );
        if self.blood > 0.002 {
            let blood = linear_gradient(
                180.0,
                linear_color_stop(rgb_a(0xa3121f, self.blood), 0.0),
                linear_color_stop(rgb_a(0x4a060d, self.blood), 1.0),
            );
            let size = (self.width, HEIGHT);
            fill_rounded((0.0, 0.0), size, CORNER, blood, at, window);
        }
        for (i, ((line, left), pose)) in self.letters.iter().zip(&self.poses).enumerate() {
            let left = PAD + left;
            let middle = (left + line.width.as_f32() / 2.0, MIDDLE);
            let hang = if self.hanging == Some(i) {
                self.hang
            } else {
                0.0
            };
            let moved = Affine::rotate(hang)
                .then(Affine::translate(pose.x, pose.y))
                .then(Affine::rotate(pose.turn));
            let at = at.then(moved.about(middle));
            paint_letters(line, (left, MIDDLE), self.ink, at, None, window);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_that_shows_it_hangs_upside_down() {
        assert_eq!(hanging("Perfectly normal"), Some(8));
        assert_eq!(hanging("Sign in"), Some(3));
        assert_eq!(hanging("oolio"), None);
    }

    #[test]
    fn letters_swap_places_and_come_back() {
        let end = pose(Mood::Turned, 2, 31.0, Pose::default(), TURN);
        assert_eq!((end.x, end.y, end.turn.abs()), (31.0, 0.0, 360.0));
        let back = pose(Mood::Calm, 2, 31.0, end, CALM);
        assert!(back.x.abs() < 0.1 && back.turn.abs() < 1.0);
    }

    #[test]
    fn haunted_letters_drift_only_a_little() {
        for i in 0..16 {
            for step in 0..100 {
                let at = pose(Mood::Haunted, i, 0.0, Pose::default(), step as f32 * 0.07);
                assert!(at.y.abs() <= 2.6 && at.turn.abs() <= 11.0);
            }
        }
    }
}
