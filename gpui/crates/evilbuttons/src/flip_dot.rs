//! FlipDotButton: an old bus display made of little flipping discs. They turn
//! under your cursor, and a click sends a wave with a message.

use gpui::{
    App, ClickEvent, Context, ElementId, InteractiveElement, IntoElement, MouseMoveEvent,
    RenderOnce, SharedString, StatefulInteractiveElement, Task, Window, px, quad,
    transparent_black,
};
use std::{
    cell::Cell,
    f32::consts::{PI, TAU},
    rc::Rc,
};

use crate::interaction::{ClickHandler, wire};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{Affine, FocusRing, Press, Pressed, V2, fill_polygons, painted_box};
use crate::surface::{ms, page_is_dark, rgb_a};

/// A board of flipping discs.
///
/// ```ignore
/// FlipDotButton::new("bus").on_click(|_, _, _| println!("missed it"))
/// ```
#[derive(IntoElement)]
pub struct FlipDotButton {
    id: ElementId,
    label: SharedString,
    pressed_label: SharedString,
    dot_size: f32,
    hold_for: Duration,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl FlipDotButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Don't".into(),
            pressed_label: "\u{2620}boo\u{2620}".into(),
            dot_size: 4.0,
            hold_for: Duration::from_millis(1500),
            disabled: false,
            on_click: None,
        }
    }

    /// Text on the board. Letters, digits and `! ? . , ' - + :` work, plus
    /// `\u{2620}` for a skull.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Text shown for a moment after a click.
    pub fn pressed_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pressed_label = label.into();
        self
    }

    /// Size of one disc and its gap, in pixels.
    pub fn dot_size(mut self, dot_size: f32) -> Self {
        self.dot_size = dot_size.max(1.0);
        self
    }

    /// How long `pressed_label` stays up.
    pub fn hold_for(mut self, hold_for: Duration) -> Self {
        self.hold_for = hold_for;
        self
    }

    /// Fired on click. Call `window.prevent_default()` to keep the board as it is.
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

const ROWS: usize = 9;
const PAD: f32 = 4.0;
const CORNER: f32 = 6.0;

const FLIP: f32 = 0.15;
/// How long a disc stays turned after the cursor has brushed it.
const BRUSH: Duration = Duration::from_millis(280);
/// How many discs away the cursor still turns them.
const REACH: f32 = 1.7;
/// Time for the wave to cross one disc, and how wide its crest is.
const WAVE: f32 = 0.013;
const CREST: Duration = Duration::from_millis(120);

/// Each letter is a few columns of 7 discs. The lowest bit is the top disc.
fn glyph(letter: char) -> &'static [u8] {
    match letter {
        'A' => &[0x7e, 0x11, 0x11, 0x11, 0x7e],
        'B' => &[0x7f, 0x49, 0x49, 0x49, 0x36],
        'C' => &[0x3e, 0x41, 0x41, 0x41, 0x22],
        'D' => &[0x7f, 0x41, 0x41, 0x22, 0x1c],
        'E' => &[0x7f, 0x49, 0x49, 0x49, 0x41],
        'F' => &[0x7f, 0x09, 0x09, 0x09, 0x01],
        'G' => &[0x3e, 0x41, 0x49, 0x49, 0x7a],
        'H' => &[0x7f, 0x08, 0x08, 0x08, 0x7f],
        'I' => &[0x41, 0x7f, 0x41],
        'J' => &[0x20, 0x40, 0x41, 0x3f, 0x01],
        'K' => &[0x7f, 0x08, 0x14, 0x22, 0x41],
        'L' => &[0x7f, 0x40, 0x40, 0x40, 0x40],
        'M' => &[0x7f, 0x02, 0x0c, 0x02, 0x7f],
        'N' => &[0x7f, 0x04, 0x08, 0x10, 0x7f],
        'O' => &[0x3e, 0x41, 0x41, 0x41, 0x3e],
        'P' => &[0x7f, 0x09, 0x09, 0x09, 0x06],
        'Q' => &[0x3e, 0x41, 0x51, 0x21, 0x5e],
        'R' => &[0x7f, 0x09, 0x19, 0x29, 0x46],
        'S' => &[0x46, 0x49, 0x49, 0x49, 0x31],
        'T' => &[0x01, 0x01, 0x7f, 0x01, 0x01],
        'U' => &[0x3f, 0x40, 0x40, 0x40, 0x3f],
        'V' => &[0x1f, 0x20, 0x40, 0x20, 0x1f],
        'W' => &[0x3f, 0x40, 0x38, 0x40, 0x3f],
        'X' => &[0x63, 0x14, 0x08, 0x14, 0x63],
        'Y' => &[0x07, 0x08, 0x70, 0x08, 0x07],
        'Z' => &[0x61, 0x51, 0x49, 0x45, 0x43],
        '0' => &[0x3e, 0x51, 0x49, 0x45, 0x3e],
        '1' => &[0x42, 0x7f, 0x40],
        '2' => &[0x42, 0x61, 0x51, 0x49, 0x46],
        '3' => &[0x21, 0x41, 0x45, 0x4b, 0x31],
        '4' => &[0x18, 0x14, 0x12, 0x7f, 0x10],
        '5' => &[0x27, 0x45, 0x45, 0x45, 0x39],
        '6' => &[0x3c, 0x4a, 0x49, 0x49, 0x30],
        '7' => &[0x01, 0x71, 0x09, 0x05, 0x03],
        '8' => &[0x36, 0x49, 0x49, 0x49, 0x36],
        '9' => &[0x06, 0x49, 0x49, 0x29, 0x1e],
        ' ' => &[0x00, 0x00, 0x00],
        '!' => &[0x5f],
        '.' => &[0x40],
        ',' => &[0x50, 0x30],
        '\'' => &[0x07],
        '-' => &[0x08, 0x08, 0x08],
        '+' => &[0x08, 0x08, 0x3e, 0x08, 0x08],
        ':' => &[0x24],
        '\u{2620}' => &[0x1e, 0x33, 0x73, 0x1f, 0x73, 0x33, 0x1e],
        _ => &[0x02, 0x01, 0x51, 0x09, 0x06],
    }
}

fn columns_of(text: &str) -> Vec<u8> {
    let mut columns = Vec::new();
    for (i, letter) in text.to_uppercase().chars().enumerate() {
        if i > 0 {
            columns.push(0);
        }
        columns.extend(glyph(letter));
    }
    columns
}

/// The board with `text` in the middle, row by row.
fn bitmap(text: &str, columns: usize) -> Vec<bool> {
    let source = columns_of(text);
    let left = (columns - source.len()) / 2;
    let mut bits = vec![false; columns * ROWS];
    for (x, column) in source.iter().enumerate() {
        for y in 0..7 {
            bits[(y + 1) * columns + left + x] = column >> y & 1 == 1;
        }
    }
    bits
}

/// The discs and where they are headed.
struct Board {
    columns: usize,
    /// What it says before the wave has passed, and after.
    from: Vec<bool>,
    to: Vec<bool>,
    turn_at: Vec<Option<Instant>>,
    brushed_until: Vec<Option<Instant>>,
    /// 0 shows the dark side of a disc and 1 the bright one. Between them it is
    /// edge on.
    angle: Vec<f32>,
    last: Option<Instant>,
}

impl Board {
    fn new(text: Vec<bool>, columns: usize) -> Self {
        Self {
            columns,
            angle: text.iter().map(|&on| on as u8 as f32).collect(),
            turn_at: vec![None; text.len()],
            brushed_until: vec![None; text.len()],
            from: text.clone(),
            to: text,
            last: None,
        }
    }

    fn distance(&self, i: usize, (column, row): V2) -> f32 {
        ((i % self.columns) as f32 - column).hypot((i / self.columns) as f32 - row)
    }

    /// Sends a wave from `spot` that leaves `next` behind.
    fn send(&mut self, next: Vec<bool>, spot: V2, now: Instant) {
        self.from = std::mem::replace(&mut self.to, next);
        for i in 0..self.to.len() {
            let after = Duration::from_secs_f32(self.distance(i, spot) * WAVE);
            self.turn_at[i] = Some(now + CREST + after);
            self.brushed_until[i] = None;
        }
    }

    /// Turns the discs around `spot`. Returns whether there are any.
    fn brush(&mut self, spot: V2, now: Instant) -> bool {
        let mut any = false;
        for i in 0..self.to.len() {
            if self.distance(i, spot) < REACH {
                self.brushed_until[i] = Some(now + BRUSH);
                any = true;
            }
        }
        any
    }

    /// Moves every disc on to `now`. Returns whether any still has to move.
    fn tick(&mut self, now: Instant) -> bool {
        let passed = self.last.map_or(0.0, |last| {
            now.saturating_duration_since(last).as_secs_f32()
        });
        let step = (passed / FLIP).min(1.0);
        let mut busy = false;
        for i in 0..self.to.len() {
            let mut want = self.to[i];
            if let Some(at) = self.turn_at[i].filter(|&at| now < at) {
                busy = true;
                // The crest of the wave shows every disc's bright side.
                want = self.from[i] || now + CREST > at;
            }
            if self.brushed_until[i].is_some_and(|until| now < until) {
                busy = true;
                want = !want;
            }
            let want = want as u8 as f32;
            let angle = &mut self.angle[i];
            if *angle != want {
                busy = true;
                *angle = if *angle < want {
                    (*angle + step).min(want)
                } else {
                    (*angle - step).max(want)
                };
            }
        }
        // The first frame after a rest starts the clock.
        self.last = busy.then_some(now);
        busy
    }
}

struct FlipDotState {
    press: Press,
    board: Board,
    /// What the board was made for.
    texts: (SharedString, SharedString),
    /// Where the button was painted last.
    corner: Rc<Cell<V2>>,
    task: Option<Task<()>>,
}

impl Pressed for FlipDotState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl FlipDotState {
    /// The disc at a point of the window, which may lie between two.
    fn spot(&self, (x, y): V2, dot: f32) -> V2 {
        let corner = self.corner.get();
        (
            (x - corner.0 - PAD) / dot - 0.5,
            (y - corner.1 - PAD) / dot - 0.5,
        )
    }

    fn call_out(&mut self, spot: V2, hold_for: Duration, cx: &mut Context<Self>) {
        let columns = self.board.columns;
        let [resting, pressed] = [&self.texts.0, &self.texts.1].map(|s| bitmap(s, columns));
        self.board.send(pressed, spot, Instant::now());
        let after = hold_for + Duration::from_secs_f32(columns as f32 * WAVE);
        self.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(after).await;
            this.update(cx, |s, cx| {
                s.board.send(resting, spot, Instant::now());
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl RenderOnce for FlipDotButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let texts = (self.label.clone(), self.pressed_label.clone());
        let longest = columns_of(&texts.0).len().max(columns_of(&texts.1).len());
        // Both texts fit, so the width never changes.
        let columns = longest + 4;
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<FlipDotState>| {
                FlipDotState {
                    press: Press::new(
                        0.98,
                        (ms(100), Easing::SPRINGY),
                        (ms(300), Easing::SPRINGY),
                        cx,
                    ),
                    board: Board::new(bitmap(&texts.0, columns), columns),
                    texts: texts.clone(),
                    corner: Rc::default(),
                    task: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let dot = self.dot_size;
        let size = (
            columns as f32 * dot + PAD * 2.0,
            ROWS as f32 * dot + PAD * 2.0,
        );
        let dark = page_is_dark(window, cx);
        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            if s.texts != texts {
                s.board = Board::new(bitmap(&texts.0, columns), columns);
                s.texts = texts;
                s.task = None;
            }
            let busy = s.board.tick(now);
            let face = Face {
                size,
                dot,
                columns,
                angle: s.board.angle.clone(),
                scale: s.press.scale(now),
                dark,
                corner: s.corner.clone(),
                focus: ring,
            };
            let animating = busy || s.press.is_animating(now);
            (face, s.press.focus.clone(), animating)
        });
        if animating {
            window.request_animation_frame();
        }

        let button = painted_box(self.id, size, disabled, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(self.label);
        let button = wire(button, &state, &focus, disabled);
        if disabled {
            return button;
        }
        let (on_click, hold_for) = (self.on_click, self.hold_for);
        let brushed = state.clone();
        button
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                let at = (event.position.x.as_f32(), event.position.y.as_f32());
                brushed.update(cx, |s, cx| {
                    let spot = s.spot(at, dot);
                    if s.board.brush(spot, Instant::now()) {
                        cx.notify();
                    }
                });
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
                if window.default_prevented() {
                    return;
                }
                let at = event.position();
                state.update(cx, |s, cx| {
                    let spot = match event {
                        // Keyboard clicks have no position, so the wave starts in the middle.
                        ClickEvent::Keyboard(_) => {
                            (columns as f32 / 2.0 - 0.5, ROWS as f32 / 2.0 - 0.5)
                        }
                        _ => s.spot((at.x.as_f32(), at.y.as_f32()), dot),
                    };
                    s.call_out(spot, hold_for, cx);
                });
            })
    }
}

/// One frame of the button.
struct Face {
    size: V2,
    dot: f32,
    columns: usize,
    angle: Vec<f32>,
    scale: f32,
    dark: bool,
    corner: Rc<Cell<V2>>,
    focus: Option<FocusRing>,
}

/// Corners of a disc. They are tiny, so few will do.
const SIDES: usize = 14;

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        self.corner.set(origin);
        let (width, height) = self.size;
        let at = Affine::translate(origin.0, origin.1)
            .then(Affine::scale(self.scale, self.scale).about((width / 2.0, height / 2.0)));
        if let Some(focus) = self.focus {
            focus.paint_box(self.size, CORNER, at, window);
        }
        let (board, off, on) = if self.dark {
            (0xf3f2ec, 0xdedcd2, 0x141414)
        } else {
            (0x111112, 0x262628, 0xffd60a)
        };
        window.paint_quad(quad(
            at.bounds((0.0, 0.0), self.size),
            px(CORNER * self.scale),
            rgb_a(board, 1.0),
            px(0.0),
            transparent_black(),
            Default::default(),
        ));
        let radius = self.dot * 0.43;
        // Outlines, because GPUI rounds the size of a quad to whole pixels.
        let discs = |turned: bool| {
            let discs = self.angle.iter().enumerate();
            let discs = discs.filter(move |(_, angle)| (**angle >= 0.5) == turned);
            discs.map(|(i, angle)| {
                let x = PAD + ((i % self.columns) as f32 + 0.5) * self.dot;
                let y = PAD + ((i / self.columns) as f32 + 0.5) * self.dot;
                let open = (angle * PI).cos().abs().max(0.12);
                (0..SIDES)
                    .map(|side| {
                        let (sin, cos) = (TAU * side as f32 / SIDES as f32).sin_cos();
                        at.apply((x + radius * cos, y + radius * open * sin))
                    })
                    .collect()
            })
        };
        fill_polygons(discs(false), rgb_a(off, 1.0), window);
        fill_polygons(discs(true), rgb_a(on, 1.0), window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn says(board: &Board, text: &str) -> bool {
        let bits = bitmap(text, board.columns);
        board
            .angle
            .iter()
            .zip(bits)
            .all(|(&angle, on)| angle == on as u8 as f32)
    }

    fn play(board: &mut Board, mut now: Instant, millis: u64) -> Instant {
        for _ in 0..millis / 16 {
            now += ms(16);
            board.tick(now);
        }
        now
    }

    #[test]
    fn unknown_letters_show_as_questions() {
        assert_eq!(columns_of("a"), glyph('A'));
        assert_eq!(columns_of("€"), glyph('?'));
        assert_eq!(columns_of("I!"), [0x41, 0x7f, 0x41, 0, 0x5f]);
    }

    #[test]
    fn the_wave_leaves_the_new_text_and_rests() {
        let columns = columns_of("BOO").len() + 4;
        let mut board = Board::new(bitmap("HI", columns), columns);
        let now = Instant::now();
        assert!(!board.tick(now));
        board.send(bitmap("BOO", columns), (10.0, 4.0), now);
        let now = play(&mut board, now, 80);
        assert!(!says(&board, "HI") && !says(&board, "BOO"));
        let now = play(&mut board, now, 900);
        assert!(says(&board, "BOO"));
        assert!(!board.tick(now + ms(16)));
    }

    #[test]
    fn brushed_discs_turn_back() {
        let columns = 20;
        let mut board = Board::new(bitmap("HI", columns), columns);
        let now = Instant::now();
        assert!(!board.brush((-9.0, 4.0), now));
        assert!(board.brush((8.0, 4.0), now));
        board.tick(now);
        let now = play(&mut board, now, 200);
        assert!(!says(&board, "HI"));
        play(&mut board, now, 500);
        assert!(says(&board, "HI"));
    }
}
