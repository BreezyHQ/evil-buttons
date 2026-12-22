//! NeonButton: a neon sign that hums on the wall. Come close and its last letter
//! dies. A click shorts the power.

use gpui::{
    App, Bounds, ClickEvent, Context, ElementId, FontStyle, FontWeight, Hsla, IntoElement, Pixels,
    RenderOnce, ShapedLine, SharedString, StatefulInteractiveElement, Task, Window, px, quad,
    transparent_black,
};
use std::rc::Rc;

use crate::interaction::{ClickHandler, wire};
use crate::letters::{font_named, paint_glow, spread};
use crate::motion::{Duration, Easing, Instant};
use crate::social::{
    Affine, Curve, FocusRing, Glide, Near, Press, Pressed, V2, mix_oklab, paint_text, painted_box,
    since,
};
use crate::star_thief::{frames, shape};
use crate::surface::{rgb_a, shadow};

/// A neon sign with a loose connection.
///
/// ```ignore
/// NeonButton::new("sign").on_click(|_, _, _| println!("bzzt"))
/// ```
#[derive(IntoElement)]
pub struct NeonButton {
    id: ElementId,
    label: SharedString,
    color: Hsla,
    dead: Vec<usize>,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl NeonButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "HELLO".into(),
            color: rgb_a(0xff2d55, 1.0),
            // With its last letter out, the default sign says something else.
            dead: vec![4],
            disabled: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Color of the gas.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }

    /// Positions of the letters that die on hover, counted from 0.
    pub fn dead(mut self, dead: impl IntoIterator<Item = usize>) -> Self {
        self.dead = dead.into_iter().collect();
        self
    }

    /// Fired on click. Call `window.prevent_default()` to keep the power stable.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Switches the sign off.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

const SIZE: f32 = 17.0;
const TALL: f32 = 44.0;
const PAD: f32 = 24.0;
const CORNER: f32 = 12.0;
const TRACKING: f32 = 0.14 * SIZE;
/// Rounded like bent glass, where such a font is installed.
const TUBES: [&str; 3] = ["Arial Rounded MT Bold", "Varela Round", "Nunito"];

const SURGE: Duration = Duration::from_millis(950);
const SURGE_SECS: f32 = 0.95;
const DYING: f32 = 0.9;
const LINEAR: Easing = Easing::Linear;

const BOARD: u32 = 0x0d0b11;

/// The same scatter for the same letter every time, from 0 to 1.
fn scatter(seed: usize) -> f32 {
    let value = (seed as f64 * 127.1 + 11.7).sin() * 43758.5453;
    (value - value.floor()) as f32
}

/// Tubes don't fade. They strike, fail and strike again.
fn strike(t: f32, seed: usize) -> f32 {
    let late = 0.3 + scatter(seed) * 0.35;
    let keys = [
        (0.0, 1.0),
        (0.03, 0.0),
        (late, 0.0),
        (late + 0.04, 1.0),
        (late + 0.08, 0.15),
        (late + 0.16, 0.9),
        (late + 0.2, 0.2),
        (late + 0.27, 1.0),
    ];
    frames(t, 0.0, SURGE_SECS, &keys.map(|(at, v)| (at, v, LINEAR)))
}

/// A letter on its way out.
fn die(t: f32) -> f32 {
    let values = [1.0, 0.2, 0.9, 0.1, 0.7, 0.0, 0.0, 0.35, 0.0];
    let keys = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|i| (i as f32 / 8.0, values[i], LINEAR));
    frames(t, 0.0, DYING, &keys)
}

/// The light on the wall while the power fails.
fn wall(t: f32) -> f32 {
    let times = [0.0, 0.03, 0.45, 0.5, 0.6, 0.9];
    let values = [0.3, 0.0, 0.0, 0.34, 0.06, 0.3];
    let keys = [0, 1, 2, 3, 4, 5].map(|i| (times[i], values[i], Easing::EASE_IN_OUT));
    frames(t, 0.0, SURGE_SECS, &keys)
}

struct NeonState {
    press: Press,
    near: Near,
    surge: Option<Instant>,
    /// When the dead letters began to die.
    dying: Option<Instant>,
    /// Brings them back.
    revive: Glide,
    wall: Glide,
    task: Option<Task<()>>,
}

impl Pressed for NeonState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl NeonState {
    fn short(&mut self, cx: &mut Context<Self>) {
        self.surge = Some(Instant::now());
        self.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SURGE).await;
            this.update(cx, |s, cx| {
                s.surge = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// The opacity of a dead letter outside a surge.
    fn dead_light(&self, now: Instant) -> f32 {
        match self.dying {
            Some(_) => die(since(self.dying, now)),
            None => self.revive.value(now),
        }
    }

    fn settle(&mut self, near: bool, now: Instant) {
        let calm = Curve::Ease(0.08, Easing::EASE_IN_OUT);
        if self.surge.is_some() {
            // Every tube starts over once the power is back.
            self.dying = None;
            self.revive = Glide::new(1.0);
            self.wall = Glide::new(0.3);
            return;
        }
        if near && self.dying.is_none() {
            self.dying = Some(now);
        } else if !near && self.dying.is_some() {
            self.revive = Glide::new(self.dead_light(now));
            self.revive.head_for(1.0, now, 0.0, calm);
            self.dying = None;
        }
        let wall = if near { 0.42 } else { 0.3 };
        let fade = Curve::Ease(0.15, Easing::EASE_IN_OUT);
        self.wall.head_for(wall, now, 0.0, fade);
    }
}

impl RenderOnce for NeonButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state(self.id.clone(), cx, |_, cx: &mut Context<NeonState>| {
                NeonState {
                    press: Press::new(
                        1.0,
                        (Duration::ZERO, Easing::Linear),
                        (Duration::ZERO, Easing::Linear),
                        cx,
                    ),
                    near: Near::default(),
                    surge: None,
                    dying: None,
                    revive: Glide::new(1.0),
                    wall: Glide::new(0.3),
                    task: None,
                }
            });

        let now = Instant::now();
        let disabled = self.disabled;
        let font = font_named(&TUBES, FontWeight::NORMAL, FontStyle::Normal, window);
        let letters = self.label.chars();
        let letters = letters.map(|c| shape(c.to_string().into(), &font, SIZE, window));
        let (letters, word) = spread(letters.collect(), TRACKING);
        let width = PAD * 2.0 + word - TRACKING;

        let s = state.read(cx);
        let ring = s.press.focus_ring(disabled, window, cx);
        let focused = !disabled && s.press.focus.is_focused(window);
        let (face, focus, animating) = state.update(cx, |s, _| {
            let near = s.near.update(!disabled && s.press.hovered, focused);
            s.settle(near, now);
            let surge = s.surge.map(|start| since(Some(start), now));
            let light = |seed: usize| surge.map_or(1.0, |t| strike(t, seed));
            let lit = (0..letters.len())
                .map(|i| match surge {
                    None if self.dead.contains(&i) => s.dead_light(now),
                    _ => light(i + 7),
                })
                .collect();
            let face = Face {
                width,
                letters,
                lit,
                tube: light(3),
                wall: surge.map_or_else(|| s.wall.value(now), wall),
                color: self.color,
                on: !disabled,
                focus: ring,
            };
            let dying = s.dying.is_some() && !self.dead.is_empty();
            let animating = surge.is_some()
                || (dying && since(s.dying, now) < DYING)
                || s.revive.is_animating(now)
                || s.wall.is_animating(now);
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
                state.update(cx, |s, cx| s.short(cx));
            }
        })
    }
}

/// One frame of the button.
struct Face {
    width: f32,
    /// Each letter and its left edge in the word.
    letters: Vec<(ShapedLine, f32)>,
    /// How bright each letter burns, and the tube around them.
    lit: Vec<f32>,
    tube: f32,
    wall: f32,
    color: Hsla,
    on: bool,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let at = Affine::translate(origin.0, origin.1);
        let sign = at.bounds((0.0, 0.0), (self.width, TALL));
        let neon = self.color;
        let white = rgb_a(0xffffff, 1.0);
        // Light on the wall behind the sign.
        if self.on {
            let glow = shadow(0.0, 0.0, 48.0, 0.0, neon.opacity(self.wall), false);
            window.paint_drop_shadows(sign.dilate(px(12.0)), px(28.0).into(), &[glow]);
        }
        if let Some(focus) = self.focus {
            focus.paint_box((self.width, TALL), CORNER, at, window);
        }
        let board = rgb_a(BOARD, 1.0);
        fill(sign, CORNER, board, window);
        outline(sign, CORNER, 1.0, white.opacity(0.08), window);

        // The tube around the sign: cold glass first, then the light in it.
        let tube = sign.dilate(px(-5.0));
        let lit = if self.on { self.tube } else { 0.0 };
        if lit > 0.002 {
            let glow =
                [6.0, 16.0].map(|blur| shadow(0.0, 0.0, blur, 0.0, neon.opacity(lit), false));
            window.paint_drop_shadows(tube, px(8.0).into(), &glow);
            // CSS draws an outer shadow only outside its box.
            fill(tube, 8.0, board, window);
        }
        let cold = mix_oklab(neon, 0.3, rgb_a(0x26222b, 1.0));
        outline(tube, 8.0, 2.0, cold, window);
        if lit > 0.002 {
            let glow = [
                shadow(0.0, 0.0, 14.0, 0.0, neon.opacity(0.6 * lit), true),
                shadow(0.0, 0.0, 6.0, 0.0, neon.opacity(lit), true),
            ];
            window.paint_inset_shadows(tube.dilate(px(-2.0)), px(6.0).into(), &glow);
            let hot = mix_oklab(neon, 0.45, white);
            outline(tube, 8.0, 2.0, hot.opacity(lit), window);
        }

        let cold = mix_oklab(neon, 0.3, rgb_a(0x2a2630, 1.0));
        let hot = mix_oklab(neon, 0.22, white);
        for ((line, left), &lit) in self.letters.iter().zip(&self.lit) {
            let from = (PAD + left, TALL / 2.0);
            paint_text(line, from, cold, at, window);
            if self.on && lit > 0.002 {
                for blur in [18.0, 8.0, 3.0] {
                    paint_glow(line, from, blur / 2.0, neon.opacity(lit), at, window);
                }
                paint_text(line, from, hot.opacity(lit), at, window);
            }
        }
    }
}

fn fill(bounds: Bounds<Pixels>, radius: f32, color: Hsla, window: &mut Window) {
    let none = transparent_black();
    window.paint_quad(quad(
        bounds,
        px(radius),
        color,
        px(0.0),
        none,
        Default::default(),
    ));
}

fn outline(bounds: Bounds<Pixels>, radius: f32, width: f32, color: Hsla, window: &mut Window) {
    let none = transparent_black();
    window.paint_quad(quad(
        bounds,
        px(radius),
        none,
        px(width),
        color,
        Default::default(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tube_goes_dark_and_strikes_again() {
        for seed in 3..20 {
            assert_eq!(strike(0.0, seed), 1.0);
            assert!(strike(0.05, seed) < 1e-3 && strike(0.25, seed) < 1e-3);
            assert_eq!(strike(SURGE_SECS, seed), 1.0);
        }
        // Not all at once.
        assert_ne!(strike(0.45, 8), strike(0.45, 9));
    }

    #[test]
    fn a_dying_letter_ends_dark() {
        assert_eq!(die(0.0), 1.0);
        assert_eq!(die(DYING), 0.0);
        assert_eq!(die(f32::MAX), 0.0);
    }

    #[test]
    fn the_wall_ends_as_bright_as_it_began() {
        assert_eq!(wall(0.0), wall(SURGE_SECS));
        assert_eq!(wall(SURGE_SECS * 0.2), 0.0);
    }
}
