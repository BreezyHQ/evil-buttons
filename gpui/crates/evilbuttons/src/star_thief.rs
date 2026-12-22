//! StarThiefButton: a black "Star on GitHub" button whose cat leaps over the
//! label, steals the star out of the counter and wears it as the icon.

use gpui::{
    App, Background, Bounds, ClickEvent, ContentMask, Context, Corners, DispatchPhase, ElementId,
    Entity, FocusHandle, Font, FontWeight, Hsla, InteractiveElement, IntoElement, MouseExitEvent,
    MouseMoveEvent, ParentElement, PathBuilder, Pixels, Point, RenderOnce, Rgba, Role, ShapedLine,
    SharedString, StatefulInteractiveElement, Styled, TextRun, Toggled, Window, canvas, div,
    linear_color_stop, linear_gradient, point, prelude::FluentBuilder, px, quad, size,
    transparent_black,
};
use std::{rc::Rc, sync::OnceLock};

use crate::interaction::{ClickHandler, Pressable, wire};
use crate::motion::{Easing, Instant, Spring, SpringConfig, Transition};
use crate::surface::{PressMotion, ms, paint_focus_ring, rgb_a, scale_bounds, shadow};
use crate::tamper_seal::{clip_polygon, stroke_runs, svg_polylines};

type StarredHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A "Star on GitHub" button with a star in its counter. Click it and the
/// GitHub cat leaps over the label, steals the star and wears it as the icon.
///
/// ```ignore
/// StarThiefButton::new("star")
///     .count(4269)
///     .on_starred_change(|starred, _, cx| {
///         if starred {
///             cx.open_url("https://github.com/shadcn-labs/evil-buttons");
///         }
///     })
/// ```
#[derive(IntoElement)]
pub struct StarThiefButton {
    id: ElementId,
    label: SharedString,
    count: Option<u64>,
    starred: Option<bool>,
    default_starred: bool,
    charge_radius: f32,
    count_font: Option<SharedString>,
    disabled: bool,
    on_starred_change: Option<StarredHandler>,
    on_click: Option<ClickHandler>,
}

impl StarThiefButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Star on GitHub".into(),
            count: None,
            starred: None,
            default_starred: false,
            charge_radius: 90.0,
            count_font: None,
            disabled: false,
            on_starred_change: None,
            on_click: None,
        }
    }

    /// The button's text. Defaults to "Star on GitHub".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Count before the visitor's own star. One is added while starred. Leave
    /// it out to show the star alone.
    pub fn count(mut self, count: u64) -> Self {
        self.count = Some(count);
        self
    }

    /// Whether the star is stolen (controlled). The cat only moves when this
    /// value changes, so a parent that ignores `on_starred_change` keeps it still.
    pub fn starred(mut self, starred: bool) -> Self {
        self.starred = Some(starred);
        self
    }

    /// Whether the star starts out stolen (uncontrolled).
    pub fn default_starred(mut self, starred: bool) -> Self {
        self.default_starred = starred;
        self
    }

    /// How far outside the button the cursor starts to brighten the star, in
    /// pixels. Defaults to `90`.
    pub fn charge_radius(mut self, radius: f32) -> Self {
        self.charge_radius = radius;
        self
    }

    /// Font family for the count, e.g. your monospace font. Inherits by default.
    pub fn count_font(mut self, family: impl Into<SharedString>) -> Self {
        self.count_font = Some(family.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Fired with the next state when the button is clicked.
    pub fn on_starred_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_starred_change = Some(Rc::new(handler));
        self
    }

    /// Fired before the star toggles. Call `window.prevent_default()` in it to
    /// stop the toggle.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

type V2 = (f32, f32);

// ---------------------------------------------------------------------------
// Layout, in the button's own pixels (`h-9 pl-3 pr-1 gap-2`)
// ---------------------------------------------------------------------------

const HEIGHT: f32 = 36.0;
const RADIUS: f32 = 10.0;
const PAD_LEFT: f32 = 12.0;
const PAD_RIGHT: f32 = 4.0;
const GAP: f32 = 8.0;
/// The icon slot, shared by the cat and whatever it brings back.
const SLOT: f32 = 18.0;
const COUNTER_HEIGHT: f32 = 28.0;
const COUNTER_RADIUS: f32 = 7.0;
const COUNTER_PAD: f32 = 8.0;
const COUNTER_GAP: f32 = 6.0;
/// The counter's star.
const PERCH: f32 = 12.0;
const LABEL_SIZE: f32 = 14.0;
const COUNT_SIZE: f32 = 12.0;
/// Height of the window the digits roll in.
const COUNT_LINE: f32 = 24.0;

/// Centre of the icon slot.
const HOME: V2 = (PAD_LEFT + SLOT / 2.0, HEIGHT / 2.0);

/// The counter's star is drawn smaller than the one in the icon slot.
const PERCH_SCALE: f32 = PERCH / SLOT;
/// How far the number slides to centre itself once the star beside it is gone.
const NUMBER_SHIFT: f32 = -(PERCH + COUNTER_GAP) / 2.0;

// ---------------------------------------------------------------------------
// Colours. `View::paint_face` and `View::paint_light` paint the surface; the
// rest of the button only picks from here.
// ---------------------------------------------------------------------------

/// `(colour, opacity)`.
type Ink = (u32, f32);

/// The face, graded from top through the middle to the bottom.
const FACE: [u32; 3] = [0x2c2c2e, 0x18181a, 0x0d0d0e];
const FACE_HAIRLINE: Ink = (0x000000, 0.9);
const FACE_DROP: Ink = (0x000000, 0.4);
const FACE_CONTACT: Ink = (0x000000, 0.25);
const FACE_RIM: Ink = (0xffffff, 0.09);
const FACE_TOP_LIGHT: Ink = (0xffffff, 0.12);
const COUNTER_FACE: Ink = (0xffffff, 0.06);
const COUNTER_RIM: Ink = (0xffffff, 0.05);
const FOCUS_RING: Ink = (0xa1a1a1, 1.0);
const FOCUS_GAP: Ink = (0x0a0a0a, 1.0);

/// Light under the cursor: colour, then opacity at the centre and halfway out.
const SHEEN: (u32, f32, f32) = (0xffffff, 0.13, 0.04);
const SHEEN_RADII: V2 = (110.0, 60.0);
/// A hint of green around the star. It runs out before it reaches a corner.
const GLOW: (u32, f32, f32) = (0x86ef98, 0.2, 0.07);
const GLOW_RADIUS: f32 = 27.0;
/// The face while the lights are out.
const BLACKOUT: Ink = (0x000000, 0.7);

/// The label and the cat.
const TEXT: u32 = 0xfafafa;
/// The number before and after the theft.
const COUNT_TEXT: [u32; 2] = [0xa3a3a3, 0xfafafa];
/// The counter's star, uncharged and fully charged.
const PERCHED_STAR: [u32; 2] = [0xd4d4d8, 0xb5efb0];
/// The stolen star and its edge.
const LOOT: u32 = 0xb5efb0;
const LOOT_EDGE: u32 = 0x8fdc8f;
/// The outline left behind when there is no number.
const MISSING_STAR: f32 = 0.3;

fn ink((color, opacity): Ink) -> Hsla {
    rgb_a(color, opacity)
}

// ---------------------------------------------------------------------------
// Shapes
// ---------------------------------------------------------------------------

// mark-github from Octicons, MIT License, Copyright (c) GitHub Inc.
const GITHUB_MARK: &str = "M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z";

/// The mark as a polygon, centred on 0 and one unit wide.
fn github_mark() -> &'static [V2] {
    static MARK: OnceLock<Vec<V2>> = OnceLock::new();
    MARK.get_or_init(|| {
        svg_polylines(GITHUB_MARK)
            .into_iter()
            .next()
            .map_or_else(Vec::new, |(points, _)| {
                points
                    .into_iter()
                    .map(|(x, y)| ((x - 8.0) / 16.0, (y - 8.0) / 16.0))
                    .collect()
            })
    })
}

/// A five-point star with softened points, the way moulded plastic comes out,
/// centred on 0 in a box one unit wide.
fn star() -> &'static [V2] {
    static STAR: OnceLock<Vec<V2>> = OnceLock::new();
    STAR.get_or_init(|| {
        const RADIUS: f32 = 10.6;
        let points: [V2; 10] = std::array::from_fn(|i| {
            let angle = (-90.0 + i as f32 * 36.0).to_radians();
            let r = if i % 2 == 1 { RADIUS * 0.5 } else { RADIUS };
            (r * angle.cos(), 0.9 + r * angle.sin())
        });
        let toward = |a: V2, b: V2, k: f32| (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k);
        let mut out = Vec::with_capacity(10 * 7);
        for (i, &p) in points.iter().enumerate() {
            let k = if i % 2 == 1 { 0.12 } else { 0.22 };
            let start = toward(p, points[(i + 9) % 10], k);
            let end = toward(p, points[(i + 1) % 10], k);
            for s in 0..=6 {
                let t = s as f32 / 6.0;
                let q = toward(toward(start, p, t), toward(p, end, t), t);
                out.push((q.0 / 24.0, q.1 / 24.0));
            }
        }
        out
    })
}

// ---------------------------------------------------------------------------
// The heist
// ---------------------------------------------------------------------------

/// `motion`'s named easings.
const LINEAR: Easing = Easing::Linear;
const EASE_IN: Easing = Easing::CubicBezier(0.42, 0.0, 1.0, 1.0);
const EASE_OUT: Easing = Easing::EASE_OUT;
const EASE_IN_OUT: Easing = Easing::EASE_IN_OUT;
/// Tailwind's `ease-out`.
const TW_EASE_OUT: Easing = Easing::CubicBezier(0.0, 0.0, 0.2, 1.0);
/// How the cat crosses the button.
const CROSSING: Easing = Easing::CubicBezier(0.35, 0.1, 0.65, 0.95);

/// Seconds each part of the heist takes.
const CROUCH: f32 = 0.17;
const LEAP: f32 = 0.36;
const GRAB: f32 = 0.13;
const SETTLE: f32 = 0.45;
const HEIST_GLOW: f32 = 0.9;
const TAKEN_AT: f32 = CROUCH + LEAP;
const RETURN_AT: f32 = TAKEN_AT + GRAB;
/// The cat is home: the counter changes.
const LANDED_AT: f32 = RETURN_AT + LEAP;
const HEIST_END: f32 = LANDED_AT + HEIST_GLOW;

/// Seconds each part of the escape takes.
const WRIGGLE: f32 = 0.3;
const FLIGHT: f32 = 0.4;
const FREE_AT: f32 = WRIGGLE + FLIGHT;
const ESCAPE_END: f32 = FREE_AT + 0.6;

/// Keyframes over `duration` seconds from `start`, each `(offset, value, easing
/// to the next frame)`. Holds the first and last values outside that window.
fn frames(t: f32, start: f32, duration: f32, frames: &[(f32, f32, Easing)]) -> f32 {
    let t = ((t - start) / duration).clamp(0.0, 1.0);
    for pair in frames.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if t <= b.0 {
            return a.1 + (b.1 - a.1) * a.2.apply((t - a.0) / (b.0 - a.0));
        }
    }
    frames[frames.len() - 1].1
}

fn tween(t: f32, start: f32, duration: f32, from: f32, to: f32, easing: Easing) -> f32 {
    from + (to - from) * easing.apply((t - start) / duration)
}

/// The number's slide: `{ type: "spring", stiffness: 300, damping: 26 }` from 0
/// to 1, `t` seconds in.
fn slide_spring(t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let decay = 26.0 / 2.0;
    let wave = (300.0_f32 - decay * decay).sqrt();
    let (sin, cos) = (wave * t).sin_cos();
    1.0 - (-decay * t).exp() * (cos + decay / wave * sin)
}

/// Where one of the actors is: offset from the icon slot, turn and scale.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    at: V2,
    /// Degrees.
    turn: f32,
    scale: V2,
    opacity: f32,
}

/// One frame of the show.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scene {
    cat: Pose,
    loot: Pose,
    /// The star sits in the counter.
    perched: bool,
    number_x: f32,
    dark: f32,
    pulse: f32,
}

impl Scene {
    /// Everything exactly where it belongs for the given state.
    fn rest(starred: bool) -> Self {
        let pose = |shown: bool| Pose {
            at: (0.0, 0.0),
            turn: 0.0,
            scale: (1.0, 1.0),
            opacity: if shown { 1.0 } else { 0.0 },
        };
        Self {
            cat: pose(!starred),
            loot: pose(starred),
            perched: !starred,
            number_x: if starred { NUMBER_SHIFT } else { 0.0 },
            dark: 0.0,
            pulse: 0.0,
        }
    }

    /// `t` seconds into the theft, with the star `(x, y)` away from the slot.
    fn heist(t: f32, (x, y): V2) -> Self {
        if t >= HEIST_END {
            return Self::rest(true);
        }
        let mut s = Self::rest(false);
        // Lights out until the goods are home.
        s.dark = if t < LANDED_AT {
            tween(t, 0.0, 0.16, 0.0, 1.0, EASE_IN_OUT)
        } else {
            tween(t, LANDED_AT, 0.6, 1.0, 0.0, EASE_OUT)
        };
        if t < CROUCH {
            // The cat crouches, eyes on the prize.
            let k = tween(t, 0.0, CROUCH, 0.0, 1.0, EASE_OUT);
            s.cat.at.0 = -2.0 * k;
            s.cat.scale = (1.0 + 0.14 * k, 1.0 - 0.26 * k);
            return s;
        }
        if t < TAKEN_AT {
            // Over the label in one somersault.
            let k = tween(t, CROUCH, 0.1, 0.0, 1.0, EASE_IN_OUT);
            s.cat.scale = (1.14 - 0.14 * k, 0.74 + 0.26 * k);
            let spin = Easing::CubicBezier(0.3, 0.1, 0.6, 1.0);
            s.cat.turn = tween(t, CROUCH, LEAP, 0.0, 360.0, spin);
            s.cat.at = (
                tween(t, CROUCH, LEAP, -2.0, x, CROSSING),
                hop(t, CROUCH, 0.0, y),
            );
            return s;
        }
        // Got it.
        s.perched = false;
        s.loot.opacity = 1.0;
        s.number_x = NUMBER_SHIFT * slide_spring(t - RETURN_AT);
        if t < LANDED_AT {
            // And back again with the goods, while the number takes the free space.
            let k = tween(t, TAKEN_AT, GRAB, 0.0, 1.0, EASE_IN_OUT);
            s.cat.scale = (1.22 - 0.22 * k, 0.78 + 0.22 * k);
            s.cat.turn = tween(t, RETURN_AT, LEAP, 360.0, 0.0, CROSSING);
            s.cat.at = (
                tween(t, RETURN_AT, LEAP, x, 0.0, CROSSING),
                hop(t, RETURN_AT, y, 0.0),
            );
            s.loot.at = s.cat.at;
            let size = tween(t, RETURN_AT, LEAP, PERCH_SCALE, 0.72, CROSSING);
            s.loot.scale = (size, size);
            return s;
        }
        // The cat ducks behind the star, which settles into its new home.
        let duck = tween(t, LANDED_AT, 0.16, 1.0, 0.0, EASE_IN_OUT);
        s.cat.scale = (0.4 + 0.6 * duck, 0.4 + 0.6 * duck);
        s.cat.opacity = duck;
        let through = |from: f32, mid: f32, to: f32, easing: Easing| {
            let steps = [(0.0, from, easing), (0.5, mid, easing), (1.0, to, LINEAR)];
            frames(t, LANDED_AT, SETTLE, &steps)
        };
        s.loot.turn = through(-24.0, 10.0, 0.0, EASE_IN_OUT);
        let size = through(0.72, 1.28, 1.0, EASE_OUT);
        s.loot.scale = (size, size);
        s.pulse = pulse(t, LANDED_AT, HEIST_GLOW, 1.0);
        s
    }

    /// `t` seconds into the star's way back.
    fn escape(t: f32, (x, y): V2) -> Self {
        if t >= ESCAPE_END {
            return Self::rest(false);
        }
        let mut s = Self::rest(true);
        s.number_x = NUMBER_SHIFT * (1.0 - slide_spring(t));
        if t < WRIGGLE {
            // The star wriggles loose...
            let shake = [
                (0.0, 0.0, EASE_IN_OUT),
                (0.25, -20.0, EASE_IN_OUT),
                (0.5, 18.0, EASE_IN_OUT),
                (0.75, -14.0, EASE_IN_OUT),
                (1.0, 0.0, LINEAR),
            ];
            s.loot.turn = frames(t, 0.0, WRIGGLE, &shake);
            return s;
        }
        // ...and bolts back to the counter, while the cat pops up too late.
        let pop = WRIGGLE + 0.08;
        s.cat.opacity = tween(t, pop, 0.1, 0.0, 1.0, EASE_IN_OUT);
        let through = |start: f32, duration: f32, from: f32, mid: f32, to: f32| {
            let steps = [
                (0.0, from, EASE_IN_OUT),
                (0.5, mid, EASE_IN_OUT),
                (1.0, to, LINEAR),
            ];
            frames(t, start, duration, &steps)
        };
        let size = through(pop, 0.34, 0.4, 1.15, 1.0);
        s.cat.scale = (size, size);
        s.cat.turn = through(WRIGGLE + 0.2, 0.6, 0.0, 16.0, 0.0);
        if t < FREE_AT {
            let size = tween(t, WRIGGLE, FLIGHT, 1.0, PERCH_SCALE, EASE_IN_OUT);
            s.loot.scale = (size, size);
            s.loot.turn = tween(t, WRIGGLE, FLIGHT, 0.0, 216.0, EASE_OUT);
            let dash = Easing::CubicBezier(0.3, 0.0, 0.5, 1.0);
            let arc = [
                (0.0, 0.0, EASE_OUT),
                (0.45, -14.0, EASE_IN),
                (1.0, y, LINEAR),
            ];
            s.loot.at = (
                tween(t, WRIGGLE, FLIGHT, 0.0, x, dash),
                frames(t, WRIGGLE, FLIGHT, &arc),
            );
        } else {
            s.perched = true;
            s.loot = Self::rest(false).loot;
            s.pulse = pulse(t, FREE_AT, 0.6, 0.7);
        }
        s
    }
}

/// The height of a leap that clears the label.
fn hop(t: f32, start: f32, from: f32, to: f32) -> f32 {
    let arc = [
        (0.0, from, EASE_OUT),
        (0.48, -15.0, EASE_IN),
        (1.0, to, LINEAR),
    ];
    frames(t, start, LEAP, &arc)
}

/// A flash that rises quickly and fades slowly.
fn pulse(t: f32, start: f32, duration: f32, peak: f32) -> f32 {
    let flash = [
        (0.0, 0.0, EASE_OUT),
        (0.2, peak, EASE_OUT),
        (1.0, 0.0, LINEAR),
    ];
    frames(t, start, duration, &flash)
}

// ---------------------------------------------------------------------------
// The counter
// ---------------------------------------------------------------------------

/// `toLocaleString("en-US")`.
fn format_count(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The two totals ever shown, padded on the left to one width: every slot holds
/// what it shows before and after the theft. There is always room for the
/// longer one, so the button never changes width.
#[derive(Clone, Debug, Default)]
struct Tally {
    slots: Vec<(Option<char>, Option<char>)>,
    /// Empty slots in front of the shorter total.
    slack: usize,
}

impl Tally {
    fn new(count: u64) -> Self {
        let before: Vec<char> = format_count(count).chars().collect();
        let after: Vec<char> = format_count(count.saturating_add(1)).chars().collect();
        let slack = after.len() - before.len();
        let slots = after
            .iter()
            .enumerate()
            .map(|(i, &to)| (i.checked_sub(slack).map(|i| before[i]), Some(to)))
            .collect();
        Self { slots, slack }
    }
}

/// `{ stiffness: 380, damping: 26 }`.
const ROLL: SpringConfig = SpringConfig::new(380.0, 26.0);

/// One place of the counter, rolling from the old digit (0) to the new (1).
struct Digit {
    roll: Spring,
    fade: Transition,
    /// Higher places start a little later.
    due: Option<(Instant, f32)>,
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

/// Light under the cursor, and the star that shies away from it.
struct Light {
    pointer: Option<V2>,
    /// Where the sheen sits, from the button's top left corner.
    lamp: V2,
    /// Phosphor: charges while the cursor is near, then fades with second-order
    /// decay, quickly at first and then lingering.
    charge: f32,
    lean: V2,
    /// `None` while nothing moves.
    last: Option<Instant>,
    born: Instant,
}

impl Light {
    fn new() -> Self {
        Self {
            pointer: None,
            lamp: (0.0, 0.0),
            charge: 0.0,
            lean: (0.0, 0.0),
            last: None,
            born: Instant::now(),
        }
    }

    /// How strongly the cursor charges the star: 1 on the button, falling to 0
    /// at `radius` outside it.
    fn reach(&self, face: Bounds<Pixels>, radius: f32) -> f32 {
        let Some((x, y)) = self.pointer else {
            return 0.0;
        };
        let dx = (face.left().as_f32() - x)
            .max(x - face.right().as_f32())
            .max(0.0);
        let dy = (face.top().as_f32() - y)
            .max(y - face.bottom().as_f32())
            .max(0.0);
        let distance = dx.hypot(dy);
        // On the button is always in reach, even with a radius of 0.
        if distance == 0.0 {
            1.0
        } else if radius > 0.0 {
            (1.0 - distance / radius).max(0.0)
        } else {
            0.0
        }
    }

    /// Whether there is still something to undo once the pointer is gone.
    fn is_lit(&self) -> bool {
        self.charge > 0.0 || self.lean != (0.0, 0.0)
    }

    /// Advances to `now`, with the cursor charging at `lamp` (see [`Self::reach`])
    /// and the star's resting centre at `perch` in the window. Returns whether
    /// anything still moves.
    fn tick(&mut self, now: Instant, face: Bounds<Pixels>, perch: V2, lamp: f32) -> bool {
        if lamp == 0.0 && !self.is_lit() {
            self.last = None;
            return false;
        }
        let dt = self
            .last
            .map_or(0.0, |last| {
                now.saturating_duration_since(last).as_secs_f32()
            })
            .min(0.05);
        self.last = Some(now);

        self.charge += if lamp > 0.0 {
            lamp * (1.0 - self.charge) * (dt / 0.35)
        } else {
            -(0.9 * self.charge * self.charge + 0.04) * dt
        };
        self.charge = self.charge.clamp(0.0, 1.0);
        if lamp > 0.0 && self.charge > 0.998 {
            self.charge = 1.0;
        }

        let mut want = (0.0, 0.0);
        let mut fear = 0.0;
        if let Some((x, y)) = self.pointer.filter(|_| lamp > 0.0) {
            self.lamp = (x - face.left().as_f32(), y - face.top().as_f32());
            let away = (perch.0 + self.lean.0 - x, perch.1 + self.lean.1 - y);
            let distance = match away.0.hypot(away.1) {
                0.0 => 1.0,
                d => d,
            };
            fear = (1.0 - distance / 110.0).max(0.0);
            let clock = now.saturating_duration_since(self.born).as_secs_f64() * 1000.0;
            let shiver = |value: f64| value as f32 * fear * 0.5;
            want = (
                away.0 / distance * fear * 2.4 + shiver((clock / 21.0).sin()),
                away.1 / distance * fear * 2.4 + shiver((clock / 17.0).cos()),
            );
        }
        let follow = 1.0 - (-dt / 0.05).exp();
        self.lean.0 += (want.0 - self.lean.0) * follow;
        self.lean.1 += (want.1 - self.lean.1) * follow;
        if fear == 0.0 && self.lean.0.hypot(self.lean.1) < 0.02 {
            self.lean = (0.0, 0.0);
        }

        // A cursor that holds still far from the star needs no more frames.
        let charging = if lamp > 0.0 {
            self.charge < 1.0
        } else {
            self.charge > 0.0
        };
        let moving = charging || fear > 0.0 || self.lean != (0.0, 0.0);
        if !moving {
            self.last = None;
        }
        moving
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Heist,
    Escape,
}

/// The show, driven by the starred state and the clock.
struct Show {
    starred: bool,
    act: Option<(Act, Instant)>,
    /// What the counter shows; trails behind `starred` while the heist plays.
    looted: bool,
    digits: Vec<Digit>,
    /// Empty places in front of the number.
    slack: Option<Transition>,
    /// 0 = `text-neutral-400`, 1 = `text-neutral-50`.
    ink: Transition,
}

impl Show {
    fn new(starred: bool) -> Self {
        Self {
            starred,
            act: None,
            looted: starred,
            digits: Vec::new(),
            slack: None,
            ink: Transition::new(if starred { 1.0 } else { 0.0 }),
        }
    }

    fn set_looted(&mut self, looted: bool, now: Instant) {
        if self.looted == looted {
            return;
        }
        self.looted = looted;
        let to = if looted { 1.0 } else { 0.0 };
        for (place, digit) in self.digits.iter_mut().rev().enumerate() {
            digit.due = Some((now + ms(30) * place as u32, to));
        }
        self.ink.animate_to(to, ms(500), Easing::STANDARD);
    }

    /// Brings the show up to `now`. An act starts only when `starred` really
    /// changes, so a controlled parent that refuses the change never sees the
    /// cat move.
    fn advance(&mut self, starred: bool, tally: &Tally, now: Instant) {
        // Places are counted from the right, and new ones appear already settled.
        let places = tally.slots.len();
        if self.digits.len() > places {
            self.digits.drain(..self.digits.len() - places);
        }
        while self.digits.len() < places {
            let at = if self.looted { 1.0 } else { 0.0 };
            let digit = Digit {
                roll: Spring::new(at, ROLL),
                fade: Transition::new(at),
                due: None,
            };
            self.digits.insert(0, digit);
        }

        if self.starred != starred {
            // Cut short: jump to the end of this act before the next begins.
            self.set_looted(self.starred, now);
            self.starred = starred;
            self.act = Some((if starred { Act::Heist } else { Act::Escape }, now));
        }
        if let Some((act, start)) = self.act {
            let t = now.saturating_duration_since(start).as_secs_f32();
            let (counted_at, end) = match act {
                Act::Heist => (LANDED_AT, HEIST_END),
                Act::Escape => (0.0, ESCAPE_END),
            };
            if t >= counted_at {
                self.set_looted(act == Act::Heist, now);
            }
            if t >= end {
                self.act = None;
            }
        }

        for digit in &mut self.digits {
            if let Some((_, to)) = digit.due.filter(|(at, _)| *at <= now) {
                digit.due = None;
                digit.roll.set_target(to);
                digit.fade.animate_to(to, ms(180), EASE_IN_OUT);
            }
        }
        let slack = if self.looted { 0.0 } else { tally.slack as f32 };
        self.slack
            .get_or_insert_with(|| Transition::new(slack))
            .animate_to(slack, ms(300), TW_EASE_OUT);
    }

    fn is_animating(&self, now: Instant) -> bool {
        self.act.is_some()
            || self.slack.is_some_and(|slack| slack.is_animating(now))
            || self.ink.is_animating(now)
            || self
                .digits
                .iter()
                .any(|d| d.due.is_some() || !d.roll.is_settled() || d.fade.is_animating(now))
    }

    fn scene(&self, now: Instant, route: V2) -> Scene {
        let Some((act, start)) = self.act else {
            return Scene::rest(self.starred);
        };
        let t = now.saturating_duration_since(start).as_secs_f32();
        match act {
            Act::Heist => Scene::heist(t, route),
            Act::Escape => Scene::escape(t, route),
        }
    }
}

struct ThiefState {
    motion: PressMotion,
    /// The starred state when no `starred` is passed in.
    own: bool,
    show: Show,
    light: Light,
    /// `group-hover:rotate-12` on the mark, in degrees.
    tilt: Transition,
    /// Where the button and its star were last painted.
    placed: Option<(Bounds<Pixels>, V2)>,
    focus: FocusHandle,
}

impl Pressable for ThiefState {
    fn set_hovered(&mut self, hovered: bool) -> bool {
        self.tilt
            .animate_to(if hovered { 12.0 } else { 0.0 }, ms(300), Easing::SPRINGY);
        self.motion.set_hovered(hovered)
    }
    fn press(&mut self, keyboard: bool, _: &mut Window, _: &mut App) -> bool {
        self.motion.focus_visible = keyboard;
        self.motion.press()
    }
    fn release(&mut self, _: &mut Window, _: &mut App) -> bool {
        self.motion.release()
    }
}

/// The star charges from anywhere near the button, not just on it.
fn watch_pointer(
    state: Entity<ThiefState>,
    face: Bounds<Pixels>,
    radius: f32,
    disabled: bool,
    window: &mut Window,
) {
    let moved = state.clone();
    window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Capture {
            return;
        }
        moved.update(cx, |s, cx| {
            s.light.pointer = Some((event.position.x.as_f32(), event.position.y.as_f32()));
            if s.light.is_lit() || (!disabled && s.light.reach(face, radius) > 0.0) {
                cx.notify();
            }
        });
    });
    window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
        if phase != DispatchPhase::Capture {
            return;
        }
        state.update(cx, |s, cx| {
            s.light.pointer = None;
            if s.light.is_lit() {
                cx.notify();
            }
        });
    });
}

impl RenderOnce for StarThiefButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let initial = self.starred.unwrap_or(self.default_starred);
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<ThiefState>| {
                ThiefState {
                    motion: PressMotion::new(),
                    own: initial,
                    show: Show::new(initial),
                    light: Light::new(),
                    tilt: Transition::new(0.0),
                    placed: None,
                    focus: cx.focus_handle().tab_stop(true),
                }
            });

        let now = Instant::now();
        let tally = self.count.map(Tally::new);
        let (controlled, disabled, radius) = (self.starred, self.disabled, self.charge_radius);
        let (starred, view, focus, animating) = state.update(cx, |s, _| {
            let starred = controlled.unwrap_or(s.own);
            if disabled {
                s.motion.release();
            }
            match &tally {
                Some(tally) => s.show.advance(starred, tally, now),
                None => s.show.advance(starred, &Tally::default(), now),
            }
            let lit = s.placed.is_some_and(|(face, perch)| {
                let lamp = if disabled {
                    0.0
                } else {
                    s.light.reach(face, radius)
                };
                s.light.tick(now, face, perch, lamp)
            });
            let press = s.motion.frame(now);
            let view = View {
                scale: press.scale,
                tilt: s.tilt.value(now),
                charge: s.light.charge,
                lamp: s.light.lamp,
                lean: s.light.lean,
                focus_visible: !disabled
                    && (s.motion.focus_visible || window.last_input_was_keyboard())
                    && s.focus.is_focused(window),
                digits: s
                    .show
                    .digits
                    .iter_mut()
                    .map(|d| (d.roll.value(now), d.fade.value(now)))
                    .collect(),
                slack: s.show.slack.map_or(0.0, |slack| slack.value(now)),
                ink: s.show.ink.value(now),
                label: self.label.clone(),
                tally: tally.clone(),
                count_font: self.count_font.clone(),
            };
            let animating =
                press.animating || lit || s.show.is_animating(now) || s.tilt.is_animating(now);
            (starred, view, s.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let spoken = match self.count {
            Some(count) => {
                let total = format_count(count.saturating_add(starred as u64));
                format!("{}, {total} stars", self.label)
            }
            None => self.label.to_string(),
        };
        // The digits only reserve their room here; the canvas paints them.
        let zeros = tally.map(|tally| SharedString::from("0".repeat(tally.slots.len())));
        let painted = state.clone();
        let button = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(spoken)
            .aria_toggled(if starred {
                Toggled::True
            } else {
                Toggled::False
            })
            .relative()
            .flex()
            .flex_none()
            .h(px(HEIGHT))
            .items_center()
            .gap(px(GAP))
            .pl(px(PAD_LEFT))
            .pr(px(PAD_RIGHT))
            .text_size(px(LABEL_SIZE))
            .line_height(px(20.0))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(transparent_black())
            .when(disabled, |el| el.opacity(0.5).cursor_not_allowed())
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        let perch = view.paint(bounds, &painted.read(cx).show, now, window);
                        painted.update(cx, |s, _| s.placed = Some((bounds, perch)));
                        watch_pointer(painted, bounds, radius, disabled, window);
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(div().flex_none().size(px(SLOT)))
            .child(self.label)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .ml(px(4.0))
                    .h(px(COUNTER_HEIGHT))
                    .px(px(COUNTER_PAD))
                    .gap(px(COUNTER_GAP))
                    .text_size(px(COUNT_SIZE))
                    .when_some(self.count_font, |el, family| el.font_family(family))
                    .child(div().flex_none().size(px(PERCH)))
                    .children(zeros),
            );

        let button = wire(button, &state, &focus, disabled);
        if disabled {
            // The mark still tilts under the cursor.
            return button.on_hover(move |hovered, _, cx| {
                state.update(cx, |s, cx| {
                    if s.set_hovered(*hovered) {
                        cx.notify();
                    }
                });
            });
        }
        let (on_click, on_starred_change) = (self.on_click, self.on_starred_change);
        button.on_click(move |event, window, cx| {
            if let Some(handler) = on_click.as_ref() {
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
            if let Some(handler) = on_starred_change.as_ref() {
                handler(next, window, cx);
            }
        })
    }
}

// ---------------------------------------------------------------------------
// Painting
// ---------------------------------------------------------------------------

/// Everything a frame needs besides the scene itself.
struct View {
    scale: f32,
    tilt: f32,
    charge: f32,
    lamp: V2,
    lean: V2,
    focus_visible: bool,
    /// `(roll, fade)` per place.
    digits: Vec<(f32, f32)>,
    slack: f32,
    ink: f32,
    label: SharedString,
    tally: Option<Tally>,
    count_font: Option<SharedString>,
}

/// The button's own pixels, press-scaled around its centre into the window.
#[derive(Clone, Copy)]
struct Stage {
    origin: V2,
    center: V2,
    scale: f32,
}

impl Stage {
    fn map(&self, (x, y): V2) -> V2 {
        (
            self.center.0 + (self.origin.0 + x - self.center.0) * self.scale,
            self.center.1 + (self.origin.1 + y - self.center.1) * self.scale,
        )
    }

    fn point(&self, p: V2) -> Point<Pixels> {
        pt(self.map(p))
    }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(
            self.point((x, y)),
            size(px(w * self.scale), px(h * self.scale)),
        )
    }
}

fn pt((x, y): V2) -> Point<Pixels> {
    point(px(x), px(y))
}

/// Fills a polygon given in window coordinates.
fn fill(points: impl IntoIterator<Item = V2>, color: Hsla, window: &mut Window) {
    let points: Vec<_> = points.into_iter().map(pt).collect();
    let mut builder = PathBuilder::fill();
    builder.add_polygon(&points, true);
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}

fn paint_box(
    bounds: Bounds<Pixels>,
    radii: Corners<Pixels>,
    background: impl Into<Background>,
    window: &mut Window,
) {
    window.paint_quad(quad(
        bounds,
        radii,
        background,
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
}

fn mix([a, b]: [u32; 2], t: f32) -> Hsla {
    let (a, b) = (gpui::rgb(a), gpui::rgb(b));
    let t = t.clamp(0.0, 1.0);
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
    .into()
}

/// Outline of a rounded rectangle, clockwise.
fn rounded_outline(w: f32, h: f32, r: f32) -> Vec<V2> {
    let corners = [(w - r, r), (w - r, h - r), (r, h - r), (r, r)];
    let mut out = Vec::with_capacity(4 * 9);
    for (i, (cx, cy)) in corners.into_iter().enumerate() {
        for s in 0..=8 {
            let a = ((i as f32 - 1.0) * 90.0 + s as f32 * 90.0 / 8.0).to_radians();
            out.push((cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    out
}

/// Radii (as shares of the whole, widest first) of the rings that add up to
/// the gradient `peak → mid at 50% → 0`, each `step` strong.
fn gradient_rings(peak: f32, mid: f32, step: f32) -> Vec<f32> {
    let mut rings = Vec::new();
    let mut level = step / 2.0;
    while level < peak {
        rings.push(if level < mid {
            1.0 - 0.5 * level / mid
        } else {
            0.5 * (peak - level) / (peak - mid)
        });
        level += step;
    }
    rings
}

/// A CSS `radial-gradient(<radii> at <center>, …)`.
struct Radial {
    center: V2,
    radii: V2,
    color: u32,
    peak: f32,
    /// Opacity halfway out.
    mid: f32,
    step: f32,
}

impl Radial {
    /// Paints it clipped to the convex `hull`. GPUI only has linear gradients,
    /// so this is a stack of ellipses, each about as faint as one step of an
    /// 8-bit colour, which leaves no visible bands.
    fn paint(&self, hull: &[V2], stage: &Stage, window: &mut Window) {
        const SEGMENTS: usize = 48;
        for share in gradient_rings(self.peak, self.mid, self.step) {
            let mut ring: Vec<V2> = (0..SEGMENTS)
                .map(|i| {
                    let a = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
                    (
                        self.center.0 + self.radii.0 * share * a.cos(),
                        self.center.1 + self.radii.1 * share * a.sin(),
                    )
                })
                .collect();
            for (i, &a) in hull.iter().enumerate() {
                let b = hull[(i + 1) % hull.len()];
                let inside = |p: V2| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
                ring = clip_polygon(&ring, inside, None);
            }
            if ring.len() >= 3 {
                let ring = ring.into_iter().map(|p| stage.map(p));
                fill(ring, rgb_a(self.color, self.step), window);
            }
        }
    }
}

fn shape(text: SharedString, font: &Font, size: f32, window: &Window) -> ShapedLine {
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(text, px(size), &[run], None)
}

/// Paints a shaped line glyph by glyph, starting at `left` and centred on `cy`.
fn paint_line(
    line: &ShapedLine,
    size: f32,
    (left, cy): V2,
    color: Hsla,
    stage: &Stage,
    window: &mut Window,
) {
    if color.a <= 0.002 {
        return;
    }
    let baseline = cy + (line.ascent - line.descent).as_f32() / 2.0;
    let size = px(size * stage.scale);
    for run in &line.runs {
        for glyph in &run.glyphs {
            let at = stage.point((left + glyph.position.x.as_f32(), baseline));
            if glyph.is_emoji {
                window.paint_emoji(at, run.font_id, glyph.id, size).ok();
            } else {
                window
                    .paint_glyph(at, run.font_id, glyph.id, size, color)
                    .ok();
            }
        }
    }
}

/// `mask-[linear-gradient(transparent,#000_28%,#000_72%,transparent)]`: how
/// much shows at `y` (0–1) down the number's window.
fn count_mask(y: f32) -> f32 {
    (y.min(1.0 - y) / 0.28).clamp(0.0, 1.0)
}

impl View {
    /// Paints the button and returns the centre of the counter's star.
    fn paint(&self, bounds: Bounds<Pixels>, show: &Show, now: Instant, window: &mut Window) -> V2 {
        let origin = (bounds.origin.x.as_f32(), bounds.origin.y.as_f32());
        let width = bounds.size.width.as_f32();
        let stage = Stage {
            origin,
            center: (origin.0 + width / 2.0, origin.1 + HEIGHT / 2.0),
            scale: self.scale,
        };
        let mut sans = window.text_style().font();
        sans.weight = FontWeight::MEDIUM;
        let mut mono = sans.clone();
        if let Some(family) = &self.count_font {
            mono.family = family.clone();
        }
        // CSS `1ch`.
        let ch = shape("0".into(), &mono, COUNT_SIZE, window).width.as_f32();
        let number = self
            .tally
            .as_ref()
            .map(|tally| (tally, tally.slots.len() as f32 * ch));
        let counter_w = COUNTER_PAD * 2.0 + PERCH + number.map_or(0.0, |(_, w)| COUNTER_GAP + w);
        let counter_x = width - PAD_RIGHT - counter_w;
        let perch = (counter_x + COUNTER_PAD + PERCH / 2.0, HEIGHT / 2.0);
        let scene = show.scene(now, (perch.0 - HOME.0, perch.1 - HOME.1));
        let text = rgb_a(TEXT, 1.0);

        self.paint_face(bounds, window);
        self.paint_light(&stage, width, perch.0, &scene, window);

        let label = shape(self.label.clone(), &sans, LABEL_SIZE, window);
        let at = (PAD_LEFT + SLOT + GAP, HEIGHT / 2.0);
        paint_line(&label, LABEL_SIZE, at, text, &stage, window);

        let top = (HEIGHT - COUNTER_HEIGHT) / 2.0;
        let counter = stage.rect(counter_x, top, counter_w, COUNTER_HEIGHT);
        let radii = Corners::all(px(COUNTER_RADIUS * self.scale));
        paint_box(counter, radii, ink(COUNTER_FACE), window);
        window.paint_inset_shadows(
            counter,
            radii,
            &[shadow(0.0, 0.0, 0.0, 1.0, ink(COUNTER_RIM), true)],
        );

        let perched_star = |(x, y): V2| {
            star()
                .iter()
                .map(move |p| stage.map((x + p.0 * PERCH, y + p.1 * PERCH)))
        };
        if scene.perched {
            let points = perched_star((perch.0 + self.lean.0, perch.1 + self.lean.1));
            fill(points, mix(PERCHED_STAR, self.charge), window);
        } else if number.is_none() {
            // With no number to show, an outline keeps the spot from looking empty.
            let width = 1.8 / 24.0 * PERCH * self.scale;
            let outline = [(perched_star(perch).collect(), true)];
            stroke_runs(window, &outline, width, true, text.opacity(MISSING_STAR));
        }
        if let Some((tally, w)) = number {
            let x = counter_x + COUNTER_PAD + PERCH + COUNTER_GAP + scene.number_x;
            self.paint_count(tally, (x, w), &mono, ch, &stage, window);
        }

        self.paint_cat(&scene.cat, &stage, window);
        self.paint_loot(&scene.loot, &stage, window);

        (origin.0 + perch.0, origin.1 + perch.1)
    }

    /// Black, graded top to bottom: dark outer hairline, even inner ring, top
    /// highlight, soft drop.
    fn paint_face(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let face = scale_bounds(bounds, self.scale);
        let radius = px(RADIUS * self.scale);
        let radii = Corners::all(radius);
        if self.focus_visible {
            paint_focus_ring(face, radius, ink(FOCUS_RING), ink(FOCUS_GAP), window);
        }
        window.paint_drop_shadows(
            face,
            radii,
            &[
                shadow(0.0, 4.0, 12.0, -4.0, ink(FACE_DROP), false),
                shadow(0.0, 1.0, 2.0, 0.0, ink(FACE_CONTACT), false),
                shadow(0.0, 0.0, 0.0, 1.0, ink(FACE_HAIRLINE), false),
            ],
        );
        // A GPUI gradient has two stops, so each half of the face gets its own. They must not overlap,
        // or the seam shows while the button is disabled and see-through.
        let half = size(face.size.width, face.size.height * 0.5);
        let middle = point(face.origin.x, face.origin.y + half.height);
        for (origin, from, to) in [
            (face.origin, (FACE[0], 0.0), (FACE[1], 0.5)),
            (middle, (FACE[1], 0.5), (FACE[2], 1.0)),
        ] {
            let gradient = linear_gradient(
                180.0,
                linear_color_stop(gpui::rgb(from.0), from.1),
                linear_color_stop(gpui::rgb(to.0), to.1),
            );
            let bounds = Bounds::new(origin, half);
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                paint_box(face, radii, gradient, window);
            });
        }
        window.paint_inset_shadows(
            face,
            radii,
            &[
                shadow(0.0, 1.0, 0.0, 0.0, ink(FACE_TOP_LIGHT), true),
                shadow(0.0, 0.0, 0.0, 1.0, ink(FACE_RIM), true),
            ],
        );
    }

    /// Light under the cursor, the blackout, and the glow around the star.
    fn paint_light(
        &self,
        stage: &Stage,
        width: f32,
        perch_x: f32,
        scene: &Scene,
        window: &mut Window,
    ) {
        let hull = rounded_outline(width, HEIGHT, RADIUS);
        Radial {
            center: self.lamp,
            radii: SHEEN_RADII,
            color: SHEEN.0,
            peak: SHEEN.1 * self.charge,
            mid: SHEEN.2 * self.charge,
            step: 1.0 / 255.0,
        }
        .paint(&hull, stage, window);
        if scene.dark > 0.0 {
            let radii = Corners::all(px(RADIUS * self.scale));
            let shade = ink(BLACKOUT).opacity(scene.dark);
            paint_box(stage.rect(0.0, 0.0, width, HEIGHT), radii, shade, window);
        }
        // The glow is wherever the star is, even halfway through a leap.
        let (x, stolen) = if scene.perched {
            (perch_x, 0.0)
        } else {
            (HOME.0 + scene.loot.at.0, 1.0)
        };
        let strength = f32::max(stolen * 0.65, self.charge * 0.45) + scene.pulse * 0.35;
        Radial {
            center: (x, HEIGHT / 2.0),
            radii: (GLOW_RADIUS, GLOW_RADIUS),
            color: GLOW.0,
            peak: GLOW.1 * strength,
            mid: GLOW.2 * strength,
            step: 2.0 / 255.0,
        }
        .paint(&hull, stage, window);
    }

    /// The number: both totals, with the changed digits rolling between them.
    /// `left` and `width` place the window it is seen through.
    fn paint_count(
        &self,
        tally: &Tally,
        (left, width): V2,
        mono: &Font,
        ch: f32,
        stage: &Stage,
        window: &mut Window,
    ) {
        let color = mix(COUNT_TEXT, self.ink);
        let top = (HEIGHT - COUNT_LINE) / 2.0;
        let clip = stage.rect(left, top, width, COUNT_LINE);
        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
            let slots = tally.slots.iter().zip(&self.digits).enumerate();
            for (i, (&(from, to), &(roll, fade))) in slots {
                let x = left + (i as f32 - self.slack) * ch;
                let travel = COUNT_LINE * 0.8;
                let both = if from == to {
                    [(from, 0.0, 1.0), (None, 0.0, 0.0)]
                } else {
                    [
                        (from, -travel * roll, 1.0 - fade),
                        (to, travel * (1.0 - roll), fade),
                    ]
                };
                for (c, y, opacity) in both {
                    let Some(c) = c.filter(|_| opacity > 0.002) else {
                        continue;
                    };
                    let line = shape(c.to_string().into(), mono, COUNT_SIZE, window);
                    let at = (x, HEIGHT / 2.0 + y);
                    let paint = |shown: f32, window: &mut Window| {
                        let color = color.opacity(opacity * shown);
                        paint_line(&line, COUNT_SIZE, at, color, stage, window);
                    };
                    if y.abs() < 0.05 {
                        paint(1.0, window);
                        continue;
                    }
                    // Fades out towards the top and bottom, one row at a time.
                    for row in 0..COUNT_LINE as usize {
                        let shown = count_mask((row as f32 + 0.5) / COUNT_LINE);
                        let bounds = stage.rect(left, top + row as f32, width, 1.0);
                        window.with_content_mask(Some(ContentMask { bounds }), |window| {
                            paint(shown, window);
                        });
                    }
                }
            }
        });
    }

    fn paint_cat(&self, pose: &Pose, stage: &Stage, window: &mut Window) {
        if pose.opacity <= 0.002 {
            return;
        }
        let points = pose.place(github_mark(), self.tilt, stage);
        fill(points, rgb_a(TEXT, pose.opacity), window);
    }

    fn paint_loot(&self, pose: &Pose, stage: &Stage, window: &mut Window) {
        if pose.opacity <= 0.002 {
            return;
        }
        let outline = pose.place(star(), 0.0, stage);
        fill(outline.iter().copied(), rgb_a(LOOT, pose.opacity), window);
        let width = 0.9 / 24.0 * SLOT * pose.scale.0 * self.scale;
        let edge = rgb_a(LOOT_EDGE, pose.opacity);
        stroke_runs(window, &[(outline, true)], width, true, edge);
    }
}

impl Pose {
    /// Maps a shape one unit wide from the icon slot into the window, turned by
    /// `tilt` more degrees.
    fn place(&self, points: &[V2], tilt: f32, stage: &Stage) -> Vec<V2> {
        let (sin, cos) = (self.turn + tilt).to_radians().sin_cos();
        points
            .iter()
            .map(|&(x, y)| {
                let (x, y) = (x * SLOT, y * SLOT);
                stage.map((
                    HOME.0 + self.at.0 + (x * cos - y * sin) * self.scale.0,
                    HOME.1 + self.at.1 + (x * sin + y * cos) * self.scale.1,
                ))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROUTE: V2 = (150.0, 0.0);

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.02
    }

    /// Runs the show for `millis` at 60fps, from `now`.
    fn play(show: &mut Show, starred: bool, tally: &Tally, now: &mut Instant, millis: u64) {
        let end = *now + ms(millis);
        while *now < end {
            *now += ms(16);
            show.advance(starred, tally, *now);
        }
    }

    #[test]
    fn counts_have_commas() {
        for (count, text) in [
            (0, "0"),
            (999, "999"),
            (1000, "1,000"),
            (4269, "4,269"),
            (1234567, "1,234,567"),
        ] {
            assert_eq!(format_count(count), text);
        }
    }

    #[test]
    fn the_longer_count_always_has_room() {
        let tally = Tally::new(999);
        assert_eq!(tally.slots.len(), "1,000".len());
        assert_eq!(tally.slack, 2);
        assert_eq!(tally.slots[1], (None, Some(',')));
        assert_eq!(tally.slots[2], (Some('9'), Some('0')));
        let same = Tally::new(4269);
        assert_eq!((same.slots.len(), same.slack), (5, 0));
        let changed = same.slots.iter().filter(|(a, b)| a != b).count();
        assert_eq!(changed, 2, "only the 6 and the 9 roll");
    }

    #[test]
    fn the_scene_never_jumps() {
        for scene in [Scene::heist as fn(f32, V2) -> Scene, Scene::escape] {
            let mut last = scene(0.0, ROUTE);
            for i in 1..4000 {
                let next = scene(i as f32 / 2000.0, ROUTE);
                // Whoever can't be seen may jump.
                if last.cat.opacity > 0.0 && next.cat.opacity > 0.0 {
                    assert!((next.cat.at.0 - last.cat.at.0).abs() < 1.0);
                    assert!((next.cat.at.1 - last.cat.at.1).abs() < 0.5);
                }
                if last.loot.opacity > 0.0 && next.loot.opacity > 0.0 {
                    assert!((next.loot.at.0 - last.loot.at.0).abs() < 1.0);
                }
                assert!((next.number_x - last.number_x).abs() < 0.1);
                assert!((next.dark - last.dark).abs() < 0.02);
                last = next;
            }
        }
    }

    #[test]
    fn the_star_changes_hands_where_it_sits() {
        let grab = Scene::heist(TAKEN_AT, ROUTE);
        assert!(!grab.perched);
        assert!(near(grab.loot.at.0, ROUTE.0) && near(grab.loot.scale.0, PERCH_SCALE));
        assert!(near(grab.cat.at.0, ROUTE.0));
        let home = Scene::heist(LANDED_AT + SETTLE, ROUTE);
        assert!(near(home.loot.at.0, 0.0) && near(home.loot.scale.0, 1.0));
        assert_eq!(home.cat.opacity, 0.0);
        let free = Scene::escape(FREE_AT - 1e-4, ROUTE);
        assert!((free.loot.at.0 - ROUTE.0).abs() < 0.2);
        assert!(near(free.loot.scale.0, PERCH_SCALE));
        assert!(Scene::escape(FREE_AT, ROUTE).perched);
        // The cat clears the top of the button by a few pixels.
        let top = (0..200)
            .map(|i| Scene::heist(i as f32 / 100.0, ROUTE).cat.at.1)
            .fold(0.0, f32::min);
        assert!((-15.0..-14.5).contains(&top), "peaked at {top}");
    }

    #[test]
    fn the_counter_changes_when_the_cat_lands() {
        let tally = Tally::new(9);
        let mut now = Instant::now();
        let mut show = Show::new(false);
        show.advance(false, &tally, now);
        assert!(show.act.is_none(), "nothing plays until the state changes");
        assert!(!show.is_animating(now));
        play(&mut show, true, &tally, &mut now, 900);
        assert!(show.act.is_some() && !show.looted);
        play(&mut show, true, &tally, &mut now, 200);
        assert!(show.looted);
        play(&mut show, true, &tally, &mut now, 1000);
        assert!(show.act.is_none());
        assert_eq!(show.scene(now, ROUTE), Scene::rest(true));
    }

    #[test]
    fn cutting_an_act_short_starts_the_next_from_its_end() {
        let tally = Tally::new(4269);
        let mut now = Instant::now();
        let mut show = Show::new(false);
        play(&mut show, true, &tally, &mut now, 400);
        show.advance(false, &tally, now);
        assert_eq!(show.act, Some((Act::Escape, now)));
        let scene = show.scene(now, ROUTE);
        assert_eq!(scene.loot, Scene::rest(true).loot);
        assert_eq!(scene.number_x, NUMBER_SHIFT);
        assert!(!show.looted);
    }

    #[test]
    fn the_star_charges_near_the_cursor_and_lets_go() {
        let face = Bounds::new(point(px(0.0), px(0.0)), size(px(200.0), px(HEIGHT)));
        let perch = (150.0, 18.0);
        let mut now = Instant::now();
        let mut light = Light::new();
        light.pointer = Some((245.0, 18.0));
        assert!(near(light.reach(face, 90.0), 0.5));
        light.pointer = Some((300.0, 18.0));
        assert_eq!(light.reach(face, 90.0), 0.0);
        assert!(!light.tick(now, face, perch, 0.0), "nothing to do");
        light.pointer = Some((160.0, 18.0));
        assert_eq!(light.reach(face, 0.0), 1.0);
        for _ in 0..60 {
            now += ms(16);
            assert!(light.tick(now, face, perch, 1.0));
        }
        assert!(light.charge > 0.9);
        assert!(light.lean.0 < -1.0, "it leans away from the cursor");
        light.pointer = None;
        let mut frames = 0;
        while light.tick(now, face, perch, 0.0) {
            now += ms(16);
            frames += 1;
            assert!(frames < 2000, "the glow has to end");
        }
        assert_eq!((light.charge, light.lean), (0.0, (0.0, 0.0)));
    }

    #[test]
    fn rings_add_up_to_the_gradient() {
        let step = 1.0 / 255.0;
        let rings = gradient_rings(0.13, 0.04, step);
        for (at, want) in [(0.01, 0.13), (0.25, 0.085), (0.5, 0.04), (0.75, 0.02)] {
            let sum = rings.iter().filter(|r| **r > at).count() as f32 * step;
            assert!((sum - want).abs() <= step, "{sum} at {at}, want {want}");
        }
        assert!(gradient_rings(0.0, 0.0, step).is_empty());
    }

    #[test]
    fn shapes_fill_their_box() {
        for shape in [github_mark(), star()] {
            assert!(shape.len() > 60);
            for &(x, y) in shape {
                assert!(x.abs() <= 0.505 && y.abs() <= 0.505, "({x}, {y})");
            }
        }
        // The outline ends back where it began, at the top of the circle.
        let mark = github_mark();
        let (first, last) = (mark[0], mark[mark.len() - 1]);
        assert!(near(first.0, last.0) && near(first.1, last.1));
    }
}
