//! RansomButton: a label cut out of newspapers, letter by letter. Hover to
//! unsettle it, and click to glue a new note.

use gpui::{
    App, ClickEvent, Context, ElementId, FontStyle, FontWeight, IntoElement, RenderOnce,
    ShapedLine, SharedString, StatefulInteractiveElement, Window,
};
use std::rc::Rc;

use crate::interaction::{ClickHandler, wire};
use crate::letters::{font_named, paint_letters};
use crate::motion::{Easing, Instant};
use crate::social::{
    Affine, Curve, FocusRing, Glide, Press, Pressed, V2, fill_polygons, painted_box,
};
use crate::star_thief::shape;
use crate::surface::{ms, rgb_a};

/// A demand, cut out of newspapers.
///
/// ```ignore
/// RansomButton::new("ransom").on_click(|_, _, _| println!("no cops"))
/// ```
#[derive(IntoElement)]
pub struct RansomButton {
    id: ElementId,
    label: SharedString,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl RansomButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Pay up".into(),
            disabled: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Fired on click. Call `window.prevent_default()` to keep the same note.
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

const TALL: f32 = 44.0;
const PAD: f32 = 4.0;
const CORNER: f32 = 4.0;
const SPACE: f32 = 12.0;

struct Paper {
    paper: u32,
    ink: u32,
    /// The first one that is installed is used: what the web version asks for,
    /// then free fonts that look alike.
    fonts: &'static [&'static str],
    weight: FontWeight,
    style: FontStyle,
    uppercase: bool,
}

const GEORGIA: &[&str] = &["Georgia", "Gelasio", "Times New Roman", "Liberation Serif"];
const IMPACT: &[&str] = &["Impact", "Anton", "Arial Narrow"];
const TIMES: &[&str] = &["Times New Roman", "Tinos", "Liberation Serif"];
const BLACK: &[&str] = &["Arial Black", "Archivo Black", "Arial"];
const COURIER: &[&str] = &["Courier New", "Courier Prime", "Liberation Mono"];
const TREBUCHET: &[&str] = &["Trebuchet MS", "Fira Sans"];

const fn cutting(
    paper: u32,
    ink: u32,
    fonts: &'static [&'static str],
    weight: FontWeight,
    uppercase: bool,
) -> Paper {
    Paper {
        paper,
        ink,
        fonts,
        weight,
        style: FontStyle::Normal,
        uppercase,
    }
}

/// Clippings from different papers.
const CUTTINGS: [Paper; 9] = [
    cutting(0xefe6d2, 0x1b1713, GEORGIA, FontWeight::BOLD, false),
    cutting(0xc8261b, 0xfff4e6, IMPACT, FontWeight::NORMAL, true),
    Paper {
        style: FontStyle::Italic,
        ..cutting(0x2b2831, 0xf4eee2, TIMES, FontWeight::BOLD, false)
    },
    cutting(0xf4c22b, 0x17151a, BLACK, FontWeight::BLACK, true),
    cutting(0xdde3e8, 0x17151a, COURIER, FontWeight::BOLD, false),
    cutting(0x1d5f6b, 0xf7efdd, GEORGIA, FontWeight::BOLD, true),
    cutting(0xd9d2c3, 0xa81d14, IMPACT, FontWeight::NORMAL, false),
    cutting(0xe88fa2, 0x231016, TREBUCHET, FontWeight::BOLD, true),
    cutting(0x2b2831, 0xf4c22b, BLACK, FontWeight::BLACK, false),
];

/// Cut out by hand, in a hurry. Corners in percent.
const CUTS: [[V2; 8]; 4] = [
    [
        (4.0, 6.0),
        (52.0, 0.0),
        (97.0, 5.0),
        (100.0, 58.0),
        (95.0, 98.0),
        (40.0, 95.0),
        (2.0, 100.0),
        (0.0, 44.0),
    ],
    [
        (0.0, 0.0),
        (46.0, 5.0),
        (100.0, 1.0),
        (95.0, 50.0),
        (99.0, 96.0),
        (54.0, 100.0),
        (5.0, 95.0),
        (3.0, 52.0),
    ],
    [
        (6.0, 2.0),
        (95.0, 0.0),
        (100.0, 40.0),
        (96.0, 100.0),
        (48.0, 96.0),
        (0.0, 98.0),
        (3.0, 60.0),
        (0.0, 22.0),
    ],
    [
        (0.0, 8.0),
        (38.0, 2.0),
        (92.0, 0.0),
        (97.0, 46.0),
        (100.0, 92.0),
        (60.0, 97.0),
        (8.0, 100.0),
        (5.0, 48.0),
    ],
];

/// The same scatter for the same letter every time, from 0 to 1.
fn scatter(seed: usize) -> f64 {
    let value = (seed as f64 * 127.1 + 11.7).sin() * 43758.5453;
    round((value - value.floor()) * 100.0) / 100.0
}

/// Like JavaScript's `Math.round`: halves go up, below zero too.
fn round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Same letter, same width, whatever it was cut from.
fn width_of(letter: char) -> f32 {
    match letter {
        'm' | 'w' | 'M' | 'W' => 31.0,
        'i' | 'l' | 'j' | 't' | 'f' | 'r' | 'I' | '1' | '!' | '.' | ',' | '\'' => 19.0,
        _ => 24.0,
    }
}

/// One letter of one note: what it was cut from, and how it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Clipping {
    paper: usize,
    cut: usize,
    height: f32,
    size: f32,
    lift: f32,
    lean: f32,
    /// The lean while the pointer is on the button.
    unsettled: f32,
    /// The lean it is slapped on with.
    thrown: f32,
}

/// Letter `i` of note number `note`.
fn clipping(i: usize, note: usize) -> Clipping {
    let seed = i * 3 + note * 17 + 1;
    let lean = round((scatter(seed) - 0.5) * 18.0);
    let lift = round((scatter(seed + 5) - 0.5) * 7.0);
    let big = scatter(seed + 9);
    Clipping {
        // Neighbours never come from the same paper.
        paper: ((scatter(note + 90) * 9.0).floor() as usize + i * 4 + note * 2) % CUTTINGS.len(),
        cut: ((scatter(seed + 2) * 4.0).floor() as usize).min(3),
        height: round(28.0 + big * 8.0) as f32,
        size: round(18.0 + big * 6.0) as f32,
        lift: lift as f32,
        lean: lean as f32,
        unsettled: (-lean + (scatter(seed + 7) - 0.5) * 8.0) as f32,
        thrown: (lean + (scatter(seed + 3) - 0.5) * 90.0) as f32,
    }
}

const SPRING: Curve = Curve::Spring(620.0, 26.0);

struct Glued {
    y: Glide,
    turn: Glide,
    scale: Glide,
    opacity: Glide,
}

impl Glued {
    /// The first note is already dry. Later ones are slapped on one by one.
    fn new(i: usize, note: usize, now: Instant) -> Self {
        let c = clipping(i, note);
        if note == 0 {
            return Self {
                y: Glide::new(c.lift),
                turn: Glide::new(c.lean),
                scale: Glide::new(1.0),
                opacity: Glide::new(1.0),
            };
        }
        let delay = i as f32 * 0.045;
        let slap = |from: f32, to: f32, curve: Curve| {
            let mut glide = Glide::new(from);
            glide.head_for(to, now, delay, curve);
            glide
        };
        Self {
            y: slap(c.lift - 16.0, c.lift, SPRING),
            turn: slap(c.thrown, c.lean, SPRING),
            scale: slap(1.7, 1.0, SPRING),
            opacity: slap(0.0, 1.0, Curve::Ease(0.05, Easing::EASE_IN_OUT)),
        }
    }
}

struct RansomState {
    press: Press,
    /// Which note this is. Every click glues a new one.
    note: usize,
    letters: Vec<Glued>,
}

impl Pressed for RansomState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl RenderOnce for RansomButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<RansomState>| {
                RansomState {
                    press: Press::new(
                        0.96,
                        (ms(100), Easing::SPRINGY),
                        (ms(300), Easing::SPRINGY),
                        cx,
                    ),
                    note: 0,
                    letters: Vec::new(),
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let note = state.read(cx).note;
        let mut x = PAD;
        let mut pieces = Vec::new();
        for (i, letter) in self.label.chars().enumerate() {
            if letter.is_whitespace() {
                x += SPACE;
                continue;
            }
            let c = clipping(i, note);
            let paper = &CUTTINGS[c.paper];
            let printed = if paper.uppercase {
                letter.to_uppercase().to_string()
            } else {
                letter.to_string()
            };
            let font = font_named(paper.fonts, paper.weight, paper.style, window);
            // They overlap by a pixel on each side.
            let width = width_of(letter);
            pieces.push(Piece {
                i,
                line: shape(printed.into(), &font, c.size, window),
                clipping: c,
                width,
                center: x - 1.0 + width / 2.0,
                pose: Pose::default(),
            });
            x += width - 2.0;
        }
        let width = x + PAD;

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let count = self.label.chars().count();
        let (face, focus, animating) = state.update(cx, |s, _| {
            if s.letters.len() != count {
                s.letters = (0..count).map(|i| Glued::new(i, note, now)).collect();
            }
            let near = s.press.hovered && !disabled;
            let mut animating = s.press.is_animating(now);
            for piece in &mut pieces {
                let glued = &mut s.letters[piece.i];
                let c = &piece.clipping;
                let (y, turn) = if near {
                    (c.lift * -1.1, c.unsettled)
                } else {
                    (c.lift, c.lean)
                };
                let delay = match (note, near) {
                    (0, false) => 0.0,
                    (0, true) => piece.i as f32 * 0.015,
                    _ => piece.i as f32 * 0.045,
                };
                glued.y.head_for(y, now, delay, SPRING);
                glued.turn.head_for(turn, now, delay, SPRING);
                piece.pose = Pose {
                    y: glued.y.value(now),
                    turn: glued.turn.value(now),
                    scale: glued.scale.value(now),
                    opacity: glued.opacity.value(now),
                };
                animating |= [&glued.y, &glued.turn, &glued.scale, &glued.opacity]
                    .iter()
                    .any(|glide| glide.is_animating(now));
            }
            // Every second cutting lies on top of its neighbours.
            pieces.sort_by_key(|piece| piece.i % 2);
            let face = Face {
                width,
                pieces,
                scale: s.press.scale(now),
                focus: ring,
            };
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let size = (width, TALL);
        let button = painted_box(self.id, size, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(self.label);
        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let on_click = self.on_click;
        button.on_click(move |event, window, cx| {
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if !window.default_prevented() {
                state.update(cx, |s, cx| {
                    s.note += 1;
                    s.letters.clear();
                    cx.notify();
                });
            }
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Pose {
    y: f32,
    turn: f32,
    scale: f32,
    opacity: f32,
}

struct Piece {
    i: usize,
    line: ShapedLine,
    clipping: Clipping,
    width: f32,
    /// Its middle, across the button.
    center: f32,
    pose: Pose,
}

/// One frame of the button.
struct Face {
    width: f32,
    pieces: Vec<Piece>,
    scale: f32,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let middle = (self.width / 2.0, TALL / 2.0);
        let at = Affine::translate(origin.0, origin.1)
            .then(Affine::scale(self.scale, self.scale).about(middle));
        if let Some(focus) = self.focus {
            focus.paint_box((self.width, TALL), CORNER, at, window);
        }
        for piece in &self.pieces {
            let pose = piece.pose;
            if pose.opacity <= 0.002 {
                continue;
            }
            // From here on, the middle of the cutting is the origin.
            let at = at
                .then(Affine::translate(piece.center, middle.1 + pose.y))
                .then(Affine::scale(pose.scale, pose.scale))
                .then(Affine::rotate(pose.turn));
            let paper = &CUTTINGS[piece.clipping.paper];
            let outline = CUTS[piece.clipping.cut].map(|(x, y)| {
                (
                    (x / 100.0 - 0.5) * piece.width,
                    (y / 100.0 - 0.5) * piece.clipping.height,
                )
            });
            let cut = outline.iter().map(|&p| at.apply(p)).collect();
            fill_polygons([cut], rgb_a(paper.paper, pose.opacity), window);
            let from = (-piece.line.width.as_f32() / 2.0, 0.0);
            let ink = rgb_a(paper.ink, pose.opacity);
            // Letters that are too wide were cut off with the paper.
            let inside = |p: V2| depth(p, &outline);
            paint_letters(&piece.line, from, ink, at, Some(&inside), window);
        }
    }
}

/// How far `p` is inside an outline. Below zero, it is outside.
fn depth(p: V2, outline: &[V2]) -> f32 {
    let mut nearest = f32::MAX;
    let mut inside = false;
    for (i, &a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy);
        let t = t.clamp(0.0, 1.0);
        nearest = nearest.min((p.0 - a.0 - dx * t).hypot(p.1 - a.1 - dy * t));
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + dx * (p.1 - a.1) / dy {
            inside = !inside;
        }
    }
    if inside { nearest } else { -nearest }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_rounds_like_javascript() {
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(-2.6), -3.0);
    }

    #[test]
    fn neighbours_come_from_different_papers() {
        for note in 0..50 {
            for i in 0..12 {
                assert_ne!(clipping(i, note).paper, clipping(i + 1, note).paper);
            }
        }
    }

    #[test]
    fn cuttings_stay_in_the_sizes_the_width_allows() {
        for note in 0..50 {
            for i in 0..12 {
                let c = clipping(i, note);
                assert!((28.0..=36.0).contains(&c.height) && (18.0..=24.0).contains(&c.size));
                assert!(c.lift.abs() <= 4.0 && c.lean.abs() <= 9.0);
            }
        }
    }

    #[test]
    fn depth_follows_dents_in_the_paper() {
        let square = [
            (0.0, 0.0),
            (5.0, 2.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (0.0, 10.0),
        ];
        assert!(depth((5.0, 1.0), &square) < 0.0);
        assert!((depth((5.0, 8.0), &square) - 2.0).abs() < 1e-3);
        assert!(depth((12.0, 5.0), &square) < -1.9);
    }
}
