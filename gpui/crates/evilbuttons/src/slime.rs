//! SlimeButton: a wet blob of slime. The drips stretch while you hover, and a
//! click squashes it and shakes the drops loose.
//!
//! The blob is the web version's own SVG filter (blur, threshold, light), run by
//! GPUI's SVG renderer. It only runs again when the slime moves.

use gpui::{
    App, ClickEvent, Context, DevicePixels, ElementId, FontWeight, Hsla, IntoElement, RenderImage,
    RenderOnce, Rgba, ShapedLine, SharedString, StatefulInteractiveElement, SvgRenderer, SvgSize,
    Window, size,
};
use std::{fmt::Write, rc::Rc, sync::Arc};

use crate::interaction::{ClickHandler, wire};
use crate::letters::paint_letters;
use crate::motion::{Duration, Easing, Instant};
use crate::picture::Picture;
use crate::social::{
    Affine, Curve, FocusRing, Glide, Press, Pressed, V2, font, mix_oklab, painted_box, since,
};
use crate::star_thief::{EASE_IN, frames, shape};
use crate::surface::rgb_a;

/// A button you'd rather not touch.
///
/// ```ignore
/// SlimeButton::new("slime").on_click(|_, _, _| println!("squish"))
/// ```
#[derive(IntoElement)]
pub struct SlimeButton {
    id: ElementId,
    label: SharedString,
    color: Hsla,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl SlimeButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Touch it".into(),
            color: rgb_a(0x7ed321, 1.0),
            disabled: false,
            on_click: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Color of the slime.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }

    /// Fired on click. Call `window.prevent_default()` to stop the squeeze.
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
const PAD: f32 = 28.0;
/// Room for the slime around the button: at the sides, above and below.
const SIDE: f32 = 16.0;
const BELOW: f32 = 64.0;
const OUT: Easing = Easing::EASE_OUT;
const WOBBLE: f32 = 0.6;
/// The last drop has fallen by then.
const SPILL: f32 = 1.2;

struct Drip {
    /// Share of the button's width.
    left: f32,
    width: f32,
    /// How far it hangs below the edge, and how much it stretches.
    hang: f32,
    reach: f32,
}

const DRIPS: [Drip; 5] = [
    drip(0.13, 13.0, 9.0, 1.9),
    drip(0.27, 9.0, 4.0, 1.5),
    drip(0.52, 11.0, 6.0, 2.3),
    drip(0.72, 15.0, 13.0, 1.6),
    drip(0.86, 9.0, 3.0, 1.7),
];

const fn drip(left: f32, width: f32, hang: f32, reach: f32) -> Drip {
    Drip {
        left,
        width,
        hang,
        reach,
    }
}

/// Width and height of the squeezed blob.
fn wobble(t: f32) -> V2 {
    let keys = |values: [f32; 5]| {
        let times = [0.0, 0.18, 0.45, 0.72, 1.0];
        let keys = [0, 1, 2, 3, 4].map(|i| (times[i], values[i], OUT));
        frames(t, 0.0, WOBBLE, &keys)
    };
    (
        keys([1.0, 1.1, 0.95, 1.03, 1.0]),
        keys([1.0, 0.76, 1.1, 0.96, 1.0]),
    )
}

/// The drop from drip `i`: how far it fell, its width and its height.
fn drop(i: usize, t: f32) -> [f32; 3] {
    let delay = 0.1 + ((i * 3) % 5) as f32 * 0.05;
    let duration = 0.55 + i as f32 * 0.05;
    let keys = |a: f32, b: f32, c: f32| {
        let keys = [(0.0, a, OUT), (0.3, b, EASE_IN), (1.0, c, EASE_IN)];
        frames(t, delay, duration, &keys)
    };
    let scale = keys(1.0, 1.0, 0.35);
    [
        keys(-6.0, 4.0, 52.0 - DRIPS[i].hang),
        scale,
        scale * keys(1.0, 1.25, 1.4),
    ]
}

/// Everything the picture depends on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Blob {
    width: f32,
    color: Hsla,
    dpr: f32,
    squeezed: V2,
    drips: [f32; 5],
    /// Falling drops, while there are any.
    drops: Option<[[f32; 3]; 5]>,
}

impl Blob {
    /// The picture's size, in whole pixels.
    fn size(&self) -> V2 {
        ((self.width + SIDE * 2.0).ceil(), SIDE + TALL + BELOW)
    }

    fn svg(&self) -> String {
        let (w, h) = self.size();
        let hex = |share: f32, other: u32| {
            let c = Rgba::from(mix_oklab(self.color, share, rgb_a(other, 1.0)));
            let [r, g, b] = [c.r, c.g, c.b].map(|c| (c * 255.0).round() as u8);
            format!("#{r:02x}{g:02x}{b:02x}")
        };
        let (top, bottom) = (hex(0.88, 0xffffff), hex(0.72, 0x0b3b12));
        // Blur and threshold makes the blobs run together, then a light makes them wet.
        let mut svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
<filter id="goo" filterUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}" color-interpolation-filters="sRGB">
<feGaussianBlur in="SourceGraphic" stdDeviation="3.2" result="blur"/>
<feColorMatrix in="blur" values="1 0 0 0 0 0 1 0 0 0 0 0 1 0 0 0 0 0 22 -10" result="goo"/>
<feGaussianBlur in="goo" stdDeviation="3" result="height"/>
<feSpecularLighting in="height" surfaceScale="5" specularConstant="0.95" specularExponent="26" lighting-color="#fbffe8" result="shine"><feDistantLight azimuth="248" elevation="48"/></feSpecularLighting>
<feComposite in="shine" in2="goo" operator="in" result="wet"/>
<feComposite in="goo" in2="wet" operator="arithmetic" k1="0" k2="1" k3="1" k4="0"/>
</filter>
<linearGradient id="body" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient>
<g filter="url(#goo)" fill="{drip}">
"##,
            drip = hex(0.74, 0x0b3b12),
        );
        // A rounded rectangle, scaled around a point: x, y, width, height.
        let mut blob = |[x, y, w, h]: [f32; 4], (ox, oy): V2, (sx, sy): V2, fill: &str| {
            let r = w.min(h) / 2.0;
            let (x, y) = (x - ox, y - oy);
            writeln!(
                svg,
                r#"<rect transform="translate({ox:.3} {oy:.3}) scale({sx:.4} {sy:.4})" x="{x:.3}" y="{y:.3}" width="{w:.3}" height="{h:.3}" rx="{r:.3}"{fill}/>"#
            )
            .ok();
        };
        let body = [SIDE, SIDE, self.width, TALL];
        let origin = (SIDE + self.width / 2.0, SIDE + TALL * 0.2);
        blob(body, origin, self.squeezed, r##" fill="url(#body)""##);
        for (i, drip) in DRIPS.iter().enumerate() {
            let left = SIDE + self.width * drip.left;
            let bottom = SIDE + TALL + drip.hang;
            let (top, long) = (SIDE + TALL - 18.0, drip.hang + 18.0);
            let shape = [left, top, drip.width, long];
            blob(shape, (left, top), (1.0, self.drips[i]), "");
            if let Some([y, wide, high]) = self.drops.map(|drops| drops[i]) {
                let (w, h) = (drip.width * 0.8, drip.width * 0.95);
                let middle = (left + drip.width / 2.0, bottom - h / 2.0 + y);
                let shape = [middle.0 - w / 2.0, middle.1 - h / 2.0, w, h];
                blob(shape, middle, (wide, high), "");
            }
        }
        svg.push_str("</g></svg>");
        svg
    }

    fn render(&self, renderer: &SvgRenderer) -> Option<Arc<RenderImage>> {
        let svg = renderer.parse_svg(self.svg().as_bytes()).ok()?;
        let (w, h) = self.size();
        let device = |v: f32| DevicePixels((v * self.dpr).round() as i32);
        let exact = SvgSize::ExactSize(size(device(w), device(h)));
        renderer.render_parsed(&svg, exact).ok()
    }
}

struct SlimeState {
    press: Press,
    squished: Option<Instant>,
    drips: [Glide; 5],
    picture: Picture<Blob>,
}

impl Pressed for SlimeState {
    fn press_state(&mut self) -> &mut Press {
        &mut self.press
    }
}

impl RenderOnce for SlimeButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            self.id.clone(),
            cx,
            |window, cx: &mut Context<SlimeState>| SlimeState {
                press: Press::new(
                    1.0,
                    (Duration::ZERO, Easing::Linear),
                    (Duration::ZERO, Easing::Linear),
                    cx,
                ),
                squished: None,
                drips: [Glide::new(1.0); 5],
                picture: Picture::new(window, cx),
            },
        );

        let now = Instant::now();
        let disabled = self.disabled;
        let font = font(FontWeight::BOLD, false, window);
        let line = shape(self.label.clone(), &font, 15.0, window);
        let width = PAD * 2.0 + line.width.as_f32();
        let dpr = window.scale_factor();
        let renderer = cx.svg_renderer();

        let ring = state.read(cx).press.focus_ring(disabled, window, cx);
        let (face, focus, animating) = state.update(cx, |s, _| {
            let near = s.press.hovered && !disabled;
            for (i, (glide, drip)) in s.drips.iter_mut().zip(&DRIPS).enumerate() {
                let i = i as f32;
                if near {
                    let slow = Easing::CubicBezier(0.3, 0.0, 0.3, 1.0);
                    let curve = Curve::Ease(1.6 + i * 0.25, slow);
                    glide.head_for(drip.reach, now, i * 0.07, curve);
                } else {
                    glide.head_for(1.0, now, 0.0, Curve::Spring(260.0, 12.0));
                }
            }
            let t = since(s.squished, now);
            let resting = |glide: &Glide| !glide.is_animating(now);
            let animating = t < SPILL || !s.drips.iter().all(resting);
            let face = Face {
                line,
                ink: mix_oklab(self.color, 0.22, rgb_a(0x06120a, 1.0)),
                blob: Blob {
                    width,
                    color: self.color,
                    // Sharp at rest. On the move a coarser picture will do, and it
                    // is ready in time for every frame.
                    dpr: if animating { dpr.min(1.0) } else { dpr },
                    squeezed: wobble(t),
                    drips: s.drips.each_ref().map(|glide| {
                        if resting(glide) {
                            glide.target()
                        } else {
                            glide.value(now)
                        }
                    }),
                    drops: (t < SPILL).then(|| [0, 1, 2, 3, 4].map(|i| drop(i, t))),
                },
                picture: s.picture.clone(),
                renderer,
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
                    s.squished = Some(Instant::now());
                    cx.notify();
                });
            }
        })
    }
}

/// One frame of the button.
struct Face {
    line: ShapedLine,
    ink: Hsla,
    blob: Blob,
    picture: Picture<Blob>,
    renderer: SvgRenderer,
    focus: Option<FocusRing>,
}

impl Face {
    fn paint(&self, origin: V2, window: &mut Window) {
        let at = Affine::translate(origin.0, origin.1);
        let width = self.blob.width;
        if let Some(focus) = self.focus {
            focus.paint_box((width, TALL), TALL / 2.0, at, window);
        }
        let bounds = at.bounds((-SIDE, -SIDE), self.blob.size());
        let make = || self.blob.render(&self.renderer);
        self.picture.paint(self.blob, bounds, make, window);

        let (wide, high) = self.blob.squeezed;
        let middle = (width / 2.0, TALL / 2.0);
        let at = at.then(Affine::scale(wide, high).about(middle));
        paint_letters(&self.line, (PAD, middle.1), self.ink, at, None, window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(drops: Option<[[f32; 3]; 5]>) -> Blob {
        Blob {
            width: 113.7,
            color: rgb_a(0x7ed321, 1.0),
            dpr: 1.0,
            squeezed: (1.0, 1.0),
            drips: [1.0; 5],
            drops,
        }
    }

    /// Opacity at a point of the picture.
    fn alpha(image: &RenderImage, w: usize, (x, y): (usize, usize)) -> u8 {
        image.as_bytes(0).unwrap()[(y * w + x) * 4 + 3]
    }

    #[test]
    fn the_filter_runs_and_the_blobs_melt_together() {
        let blob = blob(None);
        let renderer = SvgRenderer::new(Arc::new(()));
        let image = blob.render(&renderer).unwrap();
        let w = blob.size().0 as usize;
        // Inside the body, inside the longest drip, and well below both.
        assert_eq!(alpha(&image, w, (70, 36)), 255);
        let drip = 16 + (113.7 * 0.72 + 7.5) as usize;
        assert_eq!(alpha(&image, w, (drip, 63)), 255);
        assert_eq!(alpha(&image, w, (drip, 100)), 0);
        assert_eq!(alpha(&image, w, (2, 2)), 0);
    }

    #[test]
    fn a_squeeze_ends_where_it_began() {
        assert_eq!(wobble(0.0), (1.0, 1.0));
        assert_eq!(wobble(WOBBLE), (1.0, 1.0));
        assert_eq!(wobble(f32::MAX), (1.0, 1.0));
    }

    #[test]
    fn every_drop_has_fallen_in_time() {
        for (i, drip) in DRIPS.iter().enumerate() {
            let [y, wide, _] = drop(i, SPILL);
            assert_eq!(y, 52.0 - drip.hang);
            assert!((wide - 0.35).abs() < 1e-4);
        }
        // What is left of a drop is too small for the filter to show.
        let renderer = SvgRenderer::new(Arc::new(()));
        let end = [0, 1, 2, 3, 4].map(|i| drop(i, SPILL));
        let (with, without) = (blob(Some(end)), blob(None));
        let [with, without] = [with, without].map(|blob| blob.render(&renderer).unwrap());
        assert_eq!(with.as_bytes(0), without.as_bytes(0));
    }
}
