//! RetroButton: a grey 1995 desktop button. Press it, and it stops responding,
//! crashes to a blue screen and reboots.

use gpui::{
    App, ClickEvent, Context, ElementId, FocusHandle, FontStyle, FontWeight, Hsla, IntoElement,
    RenderOnce, ShapedLine, SharedString, StatefulInteractiveElement, Styled, Task, Window, fill,
    prelude::FluentBuilder,
};
use std::rc::Rc;

use crate::interaction::{ClickHandler, Pressable, wire};
use crate::letters::font_named;
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, FocusRing, HEIGHT, V2, fill_polygons, focus_ring, paint_text, painted_button, since,
};
use crate::star_thief::{frames, shape, tween};
use crate::surface::{ms, rgb_a};

type RunHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A button from a time when things crashed properly.
///
/// ```ignore
/// RetroButton::new("shutdown").on_run(|_, _| println!("it is now safe"))
/// ```
#[derive(IntoElement)]
pub struct RetroButton {
    id: ElementId,
    label: SharedString,
    hung_label: SharedString,
    crash_label: SharedString,
    crashes: bool,
    disabled: bool,
    on_run: Option<RunHandler>,
    on_click: Option<ClickHandler>,
}

impl RetroButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Shut down...".into(),
            hung_label: "Not responding".into(),
            crash_label: "Fatal exception 0E".into(),
            crashes: true,
            disabled: false,
            on_run: None,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Label while it hangs.
    pub fn hung_label(mut self, label: impl Into<SharedString>) -> Self {
        self.hung_label = label.into();
        self
    }

    /// Label on the blue screen.
    pub fn crash_label(mut self, label: impl Into<SharedString>) -> Self {
        self.crash_label = label.into();
        self
    }

    /// Let it hang and crash after a click. Turn it off for a plain old button.
    pub fn crashes(mut self, crashes: bool) -> Self {
        self.crashes = crashes;
        self
    }

    /// Fired on click, before it hangs.
    pub fn on_run(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_run = Some(Rc::new(handler));
        self
    }

    /// Fired before `on_run`. Call `window.prevent_default()` to stop the crash.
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

const PAD: f32 = 24.0;
const MIDDLE: f32 = HEIGHT / 2.0;
const SIZE: f32 = 13.0;
/// The hourglass and the space after it.
const GLASS: f32 = 13.0;
const GAP: f32 = 8.0;

/// What the web version asks for, then a free font that looks alike.
const DESKTOP: [&str; 5] = [
    "Tahoma",
    "MS Sans Serif",
    "Geneva",
    "Verdana",
    "DejaVu Sans Condensed",
];
const CONSOLE: [&str; 3] = ["Lucida Console", "DejaVu Sans Mono", "Courier New"];

/// An hourglass on a 13 by 16 grid: one string per row, "#" for ink and "o" for sand.
const HOURGLASS: [&str; 16] = [
    "#############",
    " #         # ",
    " #         # ",
    " # ooooooo # ",
    " #  ooooo  # ",
    "  #  ooo  #  ",
    "   #  o  #   ",
    "    # o #    ",
    "    #   #    ",
    "   #  o  #   ",
    "  #   o   #  ",
    " #    o    # ",
    " #   ooo   # ",
    " # ooooooo # ",
    " #ooooooooo# ",
    "#############",
];
/// The glass itself.
const BULBS: [V2; 10] = [
    (2.0, 1.0),
    (11.0, 1.0),
    (11.0, 5.0),
    (8.0, 8.0),
    (11.0, 11.0),
    (11.0, 15.0),
    (2.0, 15.0),
    (2.0, 11.0),
    (5.0, 8.0),
    (2.0, 5.0),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Hung,
    Crashed,
    Booting,
}

impl Phase {
    fn next(self) -> Option<(Duration, Phase)> {
        match self {
            Phase::Idle => None,
            Phase::Hung => Some((ms(1300), Phase::Crashed)),
            Phase::Crashed => Some((ms(1500), Phase::Booting)),
            Phase::Booting => Some((ms(900), Phase::Idle)),
        }
    }
}

struct RetroState {
    phase: Phase,
    since: Option<Instant>,
    pressed: bool,
    keyboard: bool,
    focus: FocusHandle,
    task: Option<Task<()>>,
}

impl Pressable for RetroState {
    fn set_hovered(&mut self, _: bool) -> bool {
        false
    }
    fn press(&mut self, keyboard: bool, _: &mut Window, _: &mut App) -> bool {
        self.keyboard = keyboard;
        self.pressed = true;
        true
    }
    fn release(&mut self, _: &mut Window, _: &mut App) -> bool {
        std::mem::take(&mut self.pressed)
    }
}

impl RetroState {
    fn enter(&mut self, phase: Phase, cx: &mut Context<Self>) {
        self.phase = phase;
        self.since = Some(Instant::now());
        self.task = phase.next().map(|(after, next)| {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |s, cx| s.enter(next, cx)).ok();
            })
        });
        cx.notify();
    }
}

impl RenderOnce for RetroButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<RetroState>| {
                RetroState {
                    phase: Phase::Idle,
                    since: None,
                    pressed: false,
                    keyboard: false,
                    focus: cx.focus_handle().tab_stop(true),
                    task: None,
                }
            });

        let disabled = self.disabled;
        let font = font_named(&DESKTOP, FontWeight::NORMAL, FontStyle::Normal, window);
        let line = |s: &SharedString| shape(s.clone(), &font, SIZE, window);
        let (label, hung) = (line(&self.label), line(&self.hung_label));
        // Every label shares one cell, so the width never changes.
        let widest = label
            .width
            .max(hung.width + gpui::px(GLASS + GAP))
            .max(line(&self.crash_label).width);
        let width = PAD * 2.0 + widest.as_f32();
        let console = font_named(&CONSOLE, FontWeight::BOLD, FontStyle::Normal, window);
        let crash = shape(self.crash_label.clone(), &console, 12.0, window);
        let cursor = shape("_".into(), &console, 12.0, window);

        let s = state.read(cx);
        let phase = s.phase;
        let idle = phase == Phase::Idle && !disabled;
        let face = Face {
            width,
            label,
            hung,
            crash,
            cursor,
            phase,
            t: since(s.since, Instant::now()),
            sunken: idle && s.pressed,
            boxed: !disabled && s.focus.is_focused(window),
            disabled,
            focus: focus_ring(&s.focus, s.keyboard, disabled, window, cx),
        };
        let focus = s.focus.clone();
        if phase != Phase::Idle {
            window.request_animation_frame();
        }

        // Greyed out the old way, so it doesn't fade.
        let button = painted_button(self.id, width, false, move |origin, window| {
            face.paint(origin, window);
        })
        .aria_label(match phase {
            Phase::Idle | Phase::Booting => self.label,
            Phase::Hung => self.hung_label,
            Phase::Crashed => self.crash_label,
        });
        let button = wire(button, &state, &focus, disabled)
            .cursor_default()
            .when(disabled, |el| el.cursor_not_allowed());
        if disabled {
            return button;
        }
        let (on_click, on_run, crashes) = (self.on_click, self.on_run, self.crashes);
        button.on_click(move |event, window, cx| {
            if state.read(cx).phase != Phase::Idle {
                return;
            }
            if let Some(handler) = &on_click {
                handler(event, window, cx);
            }
            if window.default_prevented() {
                return;
            }
            if let Some(handler) = &on_run {
                handler(window, cx);
            }
            if crashes {
                state.update(cx, |s, cx| s.enter(Phase::Hung, cx));
            }
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    label: ShapedLine,
    hung: ShapedLine,
    crash: ShapedLine,
    cursor: ShapedLine,
    phase: Phase,
    /// Seconds since the phase began.
    t: f32,
    sunken: bool,
    /// The dotted box that says "Enter presses this one".
    boxed: bool,
    disabled: bool,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        // Everything here is made of whole pixels.
        let dpr = window.scale_factor();
        let snap = |v: f32| (v * dpr).round() / dpr;
        let at = Affine::translate(snap(origin.0), snap(origin.1));
        if let Some(focus) = self.focus {
            focus.paint(self.width, 0.0, at, window);
        }
        let all = (self.width, HEIGHT);
        let block = |from: V2, size: V2, color: Hsla, window: &mut Window| {
            window.paint_quad(fill(at.bounds(from, size), color));
        };
        match self.phase {
            Phase::Crashed => {
                block((0.0, 0.0), all, rgb_a(0x0000aa, 1.0), window);
                let long = self.crash.width.as_f32();
                let left = (self.width - long - self.cursor.width.as_f32()) / 2.0;
                let white = rgb_a(0xffffff, 1.0);
                paint_text(&self.crash, (left, MIDDLE), white, at, window);
                if self.t % 0.7 < 0.35 {
                    paint_text(&self.cursor, (left + long, MIDDLE), white, at, window);
                }
            }
            Phase::Booting => {
                // Back from the dead, one block at a time.
                block((0.0, 0.0), all, rgb_a(0, 1.0), window);
                let left = snap((self.width - 84.0) / 2.0);
                let frame = rgb_a(0x808080, 1.0);
                block((left, 11.0), (84.0, 14.0), frame, window);
                block((left + 1.0, 12.0), (82.0, 12.0), rgb_a(0, 1.0), window);
                for i in 0..booted(self.t) {
                    let x = left + 3.0 + 8.0 * i as f32;
                    block((x, 14.0), (6.0, 8.0), rgb_a(0x4f86c6, 1.0), window);
                }
            }
            Phase::Idle | Phase::Hung => {
                block((0.0, 0.0), all, rgb_a(0xc0c0c0, 1.0), window);
                for (depth, light, dark) in bevel(self.sunken) {
                    let (w, h) = all;
                    let (light, dark) = (rgb_a(light, 1.0), rgb_a(dark, 1.0));
                    block((0.0, 0.0), (w, depth), light, window);
                    block((0.0, 0.0), (depth, h), light, window);
                    block((0.0, h - depth), (w, depth), dark, window);
                    block((w - depth, 0.0), (depth, h), dark, window);
                }
                if self.boxed {
                    for dot in dots(self.width) {
                        block(dot, (1.0, 1.0), rgb_a(0, 1.0), window);
                    }
                }
                self.paint_label(at, window);
                if self.phase == Phase::Hung {
                    // A window that has stopped painting goes pale.
                    let pale = tween(self.t, 0.35, 0.3, 0.0, 0.45, Easing::EASE_IN_OUT);
                    block((0.0, 0.0), all, rgb_a(0xffffff, pale), window);
                }
            }
        }
    }

    fn paint_label(&self, at: Affine, window: &mut Window) {
        let black = rgb_a(0, 1.0);
        if self.phase == Phase::Hung {
            let long = GLASS + GAP + self.hung.width.as_f32();
            let left = (self.width - long) / 2.0;
            paint_text(&self.hung, (left + GLASS + GAP, MIDDLE), black, at, window);
            let snap = |v: f32| (v * 2.0).round() / 2.0;
            let turn = Affine::rotate(flip(self.t)).about((GLASS / 2.0, 8.0));
            let glass = at
                .then(Affine::translate(snap(left), MIDDLE - 8.0))
                .then(turn);
            paint_hourglass(glass, window);
            return;
        }
        let push = if self.sunken { 1.0 } else { 0.0 };
        let left = (self.width - self.label.width.as_f32()) / 2.0 + push;
        let from = (left, MIDDLE + push);
        if self.disabled {
            // Grey ink with a white edge.
            let edge = (from.0 + 1.0, from.1 + 1.0);
            paint_text(&self.label, edge, rgb_a(0xffffff, 1.0), at, window);
            paint_text(&self.label, from, rgb_a(0x808080, 1.0), at, window);
        } else {
            paint_text(&self.label, from, black, at, window);
        }
    }
}

fn paint_hourglass(at: Affine, window: &mut Window) {
    let glass = BULBS.iter().map(|&p| at.apply(p)).collect();
    fill_polygons([glass], rgb_a(0xffffff, 1.0), window);
    for (kind, color) in [('#', 0x000000), ('o', 0x008080)] {
        let mut cells = Vec::new();
        for (y, row) in HOURGLASS.iter().enumerate() {
            // Runs of cells, so no seams show inside them while it turns.
            let row: Vec<char> = row.chars().collect();
            let mut x = 0;
            while x < row.len() {
                let run = row[x..].iter().take_while(|&&cell| cell == kind).count();
                if run > 0 {
                    let (x0, x1) = (x as f32, (x + run) as f32);
                    let (y0, y1) = (y as f32, y as f32 + 1.0);
                    let cell = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
                    cells.push(cell.map(|p| at.apply(p)).to_vec());
                }
                x += run.max(1);
            }
        }
        fill_polygons(cells, rgb_a(color, 1.0), window);
    }
}

/// The four-line bevel, from the bottom up: `(width, top left, bottom right)`.
/// The light always comes from the top left.
fn bevel(sunken: bool) -> [(f32, u32, u32); 2] {
    if sunken {
        [(2.0, 0x808080, 0xdfdfdf), (1.0, 0x0a0a0a, 0xffffff)]
    } else {
        [(2.0, 0xdfdfdf, 0x808080), (1.0, 0xffffff, 0x0a0a0a)]
    }
}

/// The dots of a 1px dotted box, 4px inside the edge.
fn dots(width: f32) -> impl Iterator<Item = V2> {
    let (w, h) = (width.floor() - 9.0, HEIGHT - 9.0);
    let across = (0..=(w / 2.0) as usize).flat_map(move |i| {
        let x = 4.0 + 2.0 * i as f32;
        [(x, 4.0), (x, 4.0 + h)]
    });
    let down = (1..(h / 2.0).ceil() as usize).flat_map(move |i| {
        let y = 4.0 + 2.0 * i as f32;
        [(4.0, y), (4.0 + w, y)]
    });
    across.chain(down)
}

/// Turn of the hourglass: it waits, flips over and waits again.
fn flip(t: f32) -> f32 {
    let keys = [
        (0.0, 0.0, Easing::Linear),
        (0.6, 0.0, Easing::EASE_IN_OUT),
        (0.85, 180.0, Easing::Linear),
        (1.0, 180.0, Easing::Linear),
    ];
    frames(t % 0.65, 0.0, 0.65, &keys)
}

/// Blocks of the boot bar so far.
fn booted(t: f32) -> usize {
    ((t / 0.075) as usize + 1).min(10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reboots_in_under_four_seconds() {
        let mut phase = Phase::Hung;
        let mut total = Duration::ZERO;
        while let Some((after, next)) = phase.next() {
            total += after;
            phase = next;
        }
        assert_eq!((phase, total), (Phase::Idle, ms(3700)));
    }

    #[test]
    fn the_hourglass_is_a_full_grid() {
        assert!(HOURGLASS.iter().all(|row| row.len() == 13));
        assert_eq!(flip(0.0), 0.0);
        assert_eq!(flip(0.64), 180.0);
    }

    #[test]
    fn dots_stay_inside_and_never_touch() {
        let dots: Vec<V2> = dots(156.5).collect();
        for (i, a) in dots.iter().enumerate() {
            assert!((4.0..=151.5).contains(&a.0) && (4.0..=31.0).contains(&a.1));
            for b in &dots[i + 1..] {
                assert!((a.0 - b.0).abs() + (a.1 - b.1).abs() > 0.5);
            }
        }
    }

    #[test]
    fn the_boot_bar_fills_up() {
        assert_eq!(booted(0.0), 1);
        assert_eq!(booted(0.68), 10);
        assert_eq!(booted(5.0), 10);
    }
}
