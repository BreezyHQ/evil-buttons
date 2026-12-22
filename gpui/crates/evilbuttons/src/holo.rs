//! HoloButton: holographic security foil. The rainbow follows your cursor, and a
//! click sends the light all the way around.
//!
//! GPUI has no blend modes or 3D transforms, so the foil is computed pixel by
//! pixel, and only when the light or the tilt changes.

use gpui::{
    App, ClickEvent, Context, ElementId, FontWeight, InteractiveElement, IntoElement,
    MouseMoveEvent, RenderImage, RenderOnce, ShapedLine, SharedString, StatefulInteractiveElement,
    Window,
};
use image::{Frame, RgbaImage};
use std::{cell::Cell, rc::Rc, sync::Arc};

use crate::interaction::{ClickHandler, wire};
use crate::letters::{paint_glow, paint_letters};
use crate::motion::{Easing, Instant, Spring, SpringConfig};
use crate::picture::Picture;
use crate::social::{
    Affine, FocusRing, Press, Pressed, Runs, V2, fill_icon, font, painted_box, since, svg, text,
};
use crate::star_thief::{frames, tween};
use crate::surface::{ms, page_is_dark, rgb_a};

/// A foil sticker that proves nothing.
///
/// ```ignore
/// HoloButton::new("seal").on_click(|_, _, _| println!("certified"))
/// ```
#[derive(IntoElement)]
pub struct HoloButton {
    id: ElementId,
    label: SharedString,
    tilt: f32,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl HoloButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Authentic".into(),
            tilt: 14.0,
            disabled: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// How far the foil tilts towards the cursor, in degrees.
    pub fn tilt(mut self, tilt: f32) -> Self {
        self.tilt = tilt;
        self
    }

    /// Fired on click. Call `window.prevent_default()` to stop the light.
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

const TALL: f32 = 40.0;
const PAD: f32 = 24.0;
const CORNER: f32 = 9.0;
/// Room around the foil for the edges that lean out.
const MARGIN: f32 = 6.0;
/// How far away the eye is.
const EYE: f32 = 420.0;

const SPRING: SpringConfig = SpringConfig::new(220.0, 24.0);
/// Where the light rests.
const REST: V2 = (0.3, 0.35);
const SWEEP: f32 = 0.9;

/// Left, top (in percent) and size of each sparkle.
const SPARKLES: [(f32, f32, f32); 6] = [
    (12.0, 24.0, 9.0),
    (30.0, 78.0, 6.0),
    (47.0, 16.0, 7.0),
    (66.0, 82.0, 9.0),
    (82.0, 26.0, 6.0),
    (93.0, 66.0, 8.0),
];

type Rgb = [f32; 3];

const fn hex(color: u32) -> Rgb {
    [
        (color >> 16 & 0xff) as f32 / 255.0,
        (color >> 8 & 0xff) as f32 / 255.0,
        (color & 0xff) as f32 / 255.0,
    ]
}

const RAINBOW: [(f32, Rgb); 8] = [
    (0.0, hex(0xff4d8d)),
    (0.13, hex(0xffb84d)),
    (0.26, hex(0xe8ff5e)),
    (0.40, hex(0x4dffa6)),
    (0.55, hex(0x4dd8ff)),
    (0.70, hex(0x7a6bff)),
    (0.86, hex(0xff5ee6)),
    (1.0, hex(0xff4d8d)),
];
const BLACK_FOIL: [(f32, Rgb); 4] = [
    (0.0, hex(0x15151b)),
    (0.38, hex(0x2c2c38)),
    (0.62, hex(0x17171e)),
    (1.0, hex(0x33333f)),
];
const SILVER_FOIL: [(f32, Rgb); 4] = [
    (0.0, hex(0xf7f7fa)),
    (0.38, hex(0xc9ccd6)),
    (0.62, hex(0xffffff)),
    (1.0, hex(0xd5d8e0)),
];

fn gradient(stops: &[(f32, Rgb)], at: f32) -> Rgb {
    let next = stops.iter().position(|stop| stop.0 >= at);
    match next {
        None => stops[stops.len() - 1].1,
        Some(0) => stops[0].1,
        Some(next) => {
            let (a, b) = (stops[next - 1], stops[next]);
            let t = (at - a.0) / (b.0 - a.0);
            [0, 1, 2].map(|i| a.1[i] + (b.1[i] - a.1[i]) * t)
        }
    }
}

/// How far along a CSS `linear-gradient(angle)` a point is, in pixels, and how
/// long the gradient is. `x` and `y` are measured from the middle of the box.
fn along(degrees: f32, (w, h): V2, (x, y): V2) -> V2 {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let length = (w * sin).abs() + (h * cos).abs();
    (x * sin - y * cos + length / 2.0, length)
}

/// Lays `top` over `under` with an opacity, through a blend mode.
fn blend(under: Rgb, top: Rgb, opacity: f32, mode: fn(f32, f32) -> f32) -> Rgb {
    [0, 1, 2].map(|i| under[i] + (mode(under[i], top[i]) - under[i]) * opacity)
}

fn color_dodge(under: f32, top: f32) -> f32 {
    if under <= 0.0 {
        0.0
    } else if top >= 1.0 {
        1.0
    } else {
        (under / (1.0 - top)).min(1.0)
    }
}

fn multiply(under: f32, top: f32) -> f32 {
    under * top
}

fn overlay(under: f32, top: f32) -> f32 {
    if under <= 0.5 {
        2.0 * under * top
    } else {
        1.0 - 2.0 * (1.0 - under) * (1.0 - top)
    }
}

/// The foil turned towards the eye: `perspective() rotateX() rotateY()` around
/// its middle.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tilt {
    x: f32,
    y: f32,
}

impl Tilt {
    /// As a matrix for `(x, y, 1)`, row by row.
    fn matrix(self) -> [Rgb; 3] {
        let (sx, cx) = self.x.to_radians().sin_cos();
        let (sy, cy) = self.y.to_radians().sin_cos();
        [
            [cy, 0.0, 0.0],
            [sy * sx, cx, 0.0],
            [sy * cx / EYE, -sx / EYE, 1.0],
        ]
    }

    /// Where a point of the foil shows up.
    fn show(self, (x, y): V2) -> V2 {
        let m = self.matrix().map(|r| r[0] * x + r[1] * y + r[2]);
        (m[0] / m[2], m[1] / m[2])
    }

    /// Which point of the foil shows up at `(x, y)`.
    fn find(self) -> impl Fn(V2) -> V2 {
        let [[a, ..], [b, c, _], [d, e, _]] = self.matrix();
        move |(x, y)| {
            // Solves x = a·u / w and y = (b·u + c·v) / w for w = d·u + e·v + 1.
            let (p, q) = (a - x * d, -x * e);
            let (r, s) = (b - y * d, c - y * e);
            let det = p * s - q * r;
            ((x * s - q * y) / det, (p * y - r * x) / det)
        }
    }

    /// Without the perspective, which hardly shows on something this small.
    fn flat(self) -> Affine {
        let [[a, ..], [b, c, _], _] = self.matrix();
        Affine::matrix([a, b, 0.0, c, 0.0, 0.0])
    }
}

/// Everything the picture depends on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Foil {
    width: f32,
    dpr: f32,
    /// Silver on dark pages, black on light ones.
    silver: bool,
    light: V2,
    sweep: f32,
    tilt: Tilt,
    scale: f32,
}

impl Foil {
    fn size(&self) -> V2 {
        ((self.width + MARGIN * 2.0).ceil(), TALL + MARGIN * 2.0)
    }

    /// The colour of a point, measured from the middle.
    fn color(&self, p: V2) -> Rgb {
        let size = (self.width, TALL);
        let (at, length) = along(120.0, size, p);
        let foil = if self.silver {
            &SILVER_FOIL
        } else {
            &BLACK_FOIL
        };
        let color = gradient(foil, at / length);

        // The rainbow leans, reaches 20px further on both sides, and is three
        // times as wide as that.
        let across = self.width + 40.0;
        let hue = self.light.0 * 0.8 + self.light.1 * 0.35 + self.sweep;
        let x = p.0 + 24.0_f32.to_radians().tan() * p.1 + across / 2.0;
        let at = (x + 2.0 * across * hue) / (3.0 * across);
        let rainbow = gradient(&RAINBOW, at.rem_euclid(1.0));
        let color = if self.silver {
            blend(color, rainbow, 0.6, multiply)
        } else {
            blend(color, rainbow, 0.7, color_dodge)
        };

        // Fine ruled lines, the thing that splits the light on real foil.
        let line = |degrees: f32, period: f32| along(degrees, size, p).0.rem_euclid(period) < 0.75;
        let white = if line(58.0, 2.5) { 0.22 } else { 0.0 };
        let black = if line(-58.0, 3.0) { 0.16 } else { 0.0 };
        let opacity = white + black * (1.0 - white);
        let color = if opacity > 0.0 {
            blend(color, [white / opacity; 3], opacity, overlay)
        } else {
            color
        };

        let from = (
            p.0 - (self.light.0 - 0.5) * self.width,
            p.1 - (self.light.1 - 0.5) * TALL,
        );
        let away = (from.0 / 60.0).hypot(from.1 / 44.0);
        let glare = if away < 0.55 {
            0.75 + (0.18 - 0.75) * away / 0.55
        } else {
            0.18 * (1.0 - (away - 0.55) / 0.45).max(0.0)
        };
        blend(color, [1.0; 3], glare, overlay)
    }

    fn render(&self) -> Option<Arc<RenderImage>> {
        let (w, h) = self.size();
        let device = |v: f32| (v * self.dpr).round() as u32;
        let find = self.tilt.find();
        let middle = (MARGIN + self.width / 2.0, MARGIN + TALL / 2.0);
        let half = (self.width / 2.0, TALL / 2.0);
        let rim = if self.silver { 0.8 } else { 0.28 };
        let image = RgbaImage::from_fn(device(w), device(h), |x, y| {
            let at = |v: u32, middle: f32| ((v as f32 + 0.5) / self.dpr - middle) / self.scale;
            let p = find((at(x, middle.0), at(y, middle.1)));
            // Distance to the rounded edge, below zero inside.
            let (qx, qy) = (p.0.abs() - half.0 + CORNER, p.1.abs() - half.1 + CORNER);
            let out = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - CORNER;
            let edge = |at: f32| (0.5 - (out - at) * self.dpr * self.scale).clamp(0.0, 1.0);
            let covered = edge(0.0);
            if covered <= 0.0 {
                return image::Rgba([0; 4]);
            }
            let color = blend(self.color(p), [1.0; 3], rim * (1.0 - edge(-1.0)), |_, c| c);
            let [r, g, b] = color.map(|c| (c * 255.0).round() as u8);
            // GPUI wants blue first.
            image::Rgba([b, g, r, (covered * 255.0).round() as u8])
        });
        Some(Arc::new(RenderImage::new(vec![Frame::new(image)])))
    }
}

struct HoloState {
    press: Press,
    /// Where the light is, from 0 to 1 across the foil.
    light: [Spring; 2],
    tilt: [Spring; 2],
    flashed: Option<Instant>,
    /// The cursor is on the foil.
    lit: bool,
    /// Where the button was painted last.
    corner: Rc<Cell<V2>>,
    picture: Picture<Foil>,
}

impl Pressed for HoloState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl HoloState {
    fn lean(&mut self, (x, y): V2, tilt: f32) {
        self.lit = true;
        self.light[0].set_target(x);
        self.light[1].set_target(y);
        self.tilt[0].set_target((0.5 - y) * tilt);
        self.tilt[1].set_target((x - 0.5) * tilt);
    }

    fn lie_flat(&mut self) {
        self.lit = false;
        self.light[0].set_target(REST.0);
        self.light[1].set_target(REST.1);
        self.tilt.iter_mut().for_each(|tilt| tilt.set_target(0.0));
    }
}

impl RenderOnce for HoloButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            self.id.clone(),
            cx,
            |window, cx: &mut Context<HoloState>| HoloState {
                press: Press::new(
                    0.96,
                    (ms(100), Easing::SPRINGY),
                    (ms(300), Easing::SPRINGY),
                    cx,
                ),
                light: [REST.0, REST.1].map(|at| Spring::new(at, SPRING)),
                tilt: [Spring::new(0.0, SPRING); 2],
                flashed: None,
                lit: false,
                corner: Rc::default(),
                picture: Picture::new(window, cx),
            },
        );

        let now = Instant::now();
        let disabled = self.disabled;
        let silver = page_is_dark(window, cx);
        let font = font(FontWeight::SEMIBOLD, false, window);
        let line = text(self.label.clone(), &font, window);
        let width = PAD * 2.0 + line.width.as_f32();
        let dpr = window.scale_factor();

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            if s.lit && (!s.press.hovered || disabled) {
                s.lie_flat();
            }
            let light = s.light.each_mut().map(|spring| spring.value(now));
            let tilt = s.tilt.each_mut().map(|spring| spring.value(now));
            let t = since(s.flashed, now);
            let face = Face {
                foil: Foil {
                    width,
                    dpr,
                    silver,
                    light: (light[0], light[1]),
                    sweep: sweep(t),
                    tilt: Tilt {
                        x: tilt[0],
                        y: tilt[1],
                    },
                    scale: s.press.scale(now),
                },
                line,
                flash: t,
                corner: s.corner.clone(),
                picture: s.picture.clone(),
                focus: ring,
            };
            let animating = t < SWEEP.max(1.0)
                || s.press.is_animating(now)
                || s.light.iter().chain(&s.tilt).any(|s| !s.is_settled());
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
        let (on_click, tilt) = (self.on_click, self.tilt);
        let foil = state.clone();
        button
            .on_mouse_move(move |event: &MouseMoveEvent, _, cx| {
                let (x, y) = (event.position.x.as_f32(), event.position.y.as_f32());
                foil.update(cx, |s, cx| {
                    let corner = s.corner.get();
                    s.lean(((x - corner.0) / width, (y - corner.1) / TALL), tilt);
                    cx.notify();
                });
            })
            .on_click(move |event, window, cx| {
                if let Some(handler) = &on_click {
                    handler(event, window, cx);
                }
                if !window.default_prevented() {
                    state.update(cx, |s, cx| {
                        s.flashed = Some(Instant::now());
                        cx.notify();
                    });
                }
            })
    }
}

/// How far the light has gone round. At three times the width, 1.5 is one full
/// trip, so it ends where it started.
fn sweep(t: f32) -> f32 {
    if t >= SWEEP {
        0.0
    } else {
        tween(
            t,
            0.0,
            SWEEP,
            0.0,
            1.5,
            Easing::CubicBezier(0.2, 0.7, 0.2, 1.0),
        )
    }
}

/// One frame of the button.
struct Face {
    foil: Foil,
    line: ShapedLine,
    /// Seconds since the last click.
    flash: f32,
    corner: Rc<Cell<V2>>,
    picture: Picture<Foil>,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        self.corner.set(origin);
        let foil = self.foil;
        let page = Affine::translate(origin.0, origin.1);
        let middle = (foil.width / 2.0, TALL / 2.0);
        let at = page.then(Affine::scale(foil.scale, foil.scale).about(middle));
        if let Some(focus) = self.focus {
            focus.paint_box((foil.width, TALL), CORNER, at, window);
        }
        let bounds = page.bounds((-MARGIN, -MARGIN), foil.size());
        self.picture.paint(foil, bounds, || foil.render(), window);

        // From here on, the middle of the foil is the origin.
        let at = at.then(Affine::translate(middle.0, middle.1));
        let flat = at.then(foil.tilt.flat());
        let left = -self.line.width.as_f32() / 2.0;
        let ink = if foil.silver {
            let edge = rgb_a(0xffffff, 0.7);
            paint_letters(&self.line, (left, 1.0), edge, flat, None, window);
            0x0a0a0a
        } else {
            paint_glow(&self.line, (left, 1.0), 1.0, rgb_a(0, 0.55), flat, window);
            0xffffff
        };
        paint_letters(&self.line, (left, 0.0), rgb_a(ink, 1.0), flat, None, window);

        for (x, y, side) in SPARKLES {
            let (size, turn) = sparkle(self.flash - 0.05 - x * 0.004);
            if size <= 0.0 {
                continue;
            }
            let spot = ((x / 100.0 - 0.5) * foil.width, (y / 100.0 - 0.5) * TALL);
            let spot = foil.tilt.show(spot);
            let at = at
                .then(Affine::translate(spot.0, spot.1))
                .then(foil.tilt.flat())
                .then(Affine::scale(size, size))
                .then(Affine::rotate(turn))
                .then(Affine::icon((-side / 2.0, -side / 2.0), side, 10.0));
            fill_icon(&star(), at, rgb_a(0xffffff, 1.0), window);
        }
    }
}

fn star() -> Runs {
    svg("M5 0c.4 3 1.9 4.6 5 5-3.1.4-4.6 2-5 5-.4-3-1.9-4.6-5-5 3.1-.4 4.6-2 5-5Z")
}

/// Size and turn of a sparkle, `t` seconds after its turn has come.
fn sparkle(t: f32) -> V2 {
    let ease = Easing::EASE_IN_OUT;
    let keys = [(0.0, 0.0, ease), (0.5, 1.3, ease), (1.0, 0.0, ease)];
    (
        frames(t, 0.0, 0.5, &keys),
        tween(t, 0.0, 0.5, 0.0, 90.0, ease),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: Foil = Foil {
        width: 112.0,
        dpr: 1.0,
        silver: false,
        light: REST,
        sweep: 0.0,
        tilt: Tilt { x: 0.0, y: 0.0 },
        scale: 1.0,
    };

    #[test]
    fn finding_a_point_undoes_showing_it() {
        let tilt = Tilt { x: 9.0, y: -14.0 };
        let p = (40.0, -15.0);
        let back = tilt.find()(tilt.show(p));
        assert!((back.0 - p.0).abs() < 1e-3 && (back.1 - p.1).abs() < 1e-3);
        // The side that turns towards the eye looks larger.
        let near = tilt.show((50.0, 15.0)).1 - tilt.show((50.0, -15.0)).1;
        let far = tilt.show((-50.0, 15.0)).1 - tilt.show((-50.0, -15.0)).1;
        assert!((near - far).abs() > 0.5);
    }

    #[test]
    fn the_light_ends_where_it_started() {
        let round = Foil { sweep: 1.5, ..FLAT };
        for x in -5..=5 {
            let p = (x as f32 * 10.0 + 0.3, 4.0);
            let (a, b) = (FLAT.color(p), round.color(p));
            assert!((0..3).all(|i| (a[i] - b[i]).abs() < 0.01));
        }
        assert_eq!(sweep(SWEEP), 0.0);
        assert_eq!(sweep(f32::MAX), 0.0);
    }

    #[test]
    fn blend_modes_follow_css() {
        assert_eq!(color_dodge(0.0, 1.0), 0.0);
        assert_eq!(color_dodge(0.2, 1.0), 1.0);
        assert!((color_dodge(0.2, 0.5) - 0.4).abs() < 1e-6);
        assert!((overlay(0.25, 0.5) - 0.25).abs() < 1e-6);
        assert!((overlay(0.75, 1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn the_foil_is_rounded_and_opaque() {
        let image = FLAT.render().unwrap();
        let bytes = image.as_bytes(0).unwrap();
        let alpha = |x: usize, y: usize| bytes[(y * 124 + x) * 4 + 3];
        assert_eq!(alpha(62, 26), 255);
        assert_eq!(alpha(6, 6), 0);
        assert_eq!(alpha(2, 26), 0);
    }
}
