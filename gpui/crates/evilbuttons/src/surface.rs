//! The graded surface most buttons share, the light or dark face it shows, and
//! the CSS-like press/hover transitions that drive it.
//!
//! GPUI has no CSS `transform` or `filter`, so the surface is painted on a
//! `canvas` layer: the press scale shrinks the painted rect (and its hairline)
//! around its centre, and `brightness()` multiplies the gradient colours.

use gpui::{
    App, Bounds, BoxShadow, Corners, Global, Hsla, Pixels, Rgba, Window, WindowAppearance,
    linear_color_stop, linear_gradient, point, px, quad, transparent_black,
};

use crate::motion::{Duration, Easing, Instant, Transition};

/// Scale an Evil Buttons surface settles to while held.
pub const PRESS_SCALE: f32 = 0.97;

/// The colour of a button's face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// Stand out from the page: dark on a light page, light on a dark one.
    #[default]
    Auto,
    Dark,
    Light,
}

impl Tone {
    pub(crate) fn is_light(self, window: &Window, cx: &App) -> bool {
        match self {
            Self::Auto => page_is_dark(window, cx),
            Self::Dark => false,
            Self::Light => true,
        }
    }
}

/// Tells every button whether your page is dark or light, for apps whose theme
/// can differ from the system's. Without it the buttons follow the window's
/// appearance.
///
/// ```ignore
/// cx.set_global(evilbuttons::PageTheme::Dark);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageTheme {
    Dark,
    Light,
}

impl Global for PageTheme {}

/// Whether the page behind the buttons is dark.
pub(crate) fn page_is_dark(window: &Window, cx: &App) -> bool {
    match cx.try_global::<PageTheme>() {
        Some(theme) => *theme == PageTheme::Dark,
        None => matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    }
}

/// The page colour, which fills the gap between a button and its focus ring.
pub(crate) fn page_background(window: &Window, cx: &App) -> Hsla {
    let page = if page_is_dark(window, cx) {
        0x0a0a0a
    } else {
        0xffffff
    };
    rgb_a(page, 1.0)
}

/// Press, hover and focus-visible state, transitioned like the Tailwind classes
/// `transition-[scale,filter] duration-300 ease-[cubic-bezier(.34,1.35,.64,1)]`
/// with `active:duration-100 active:ease-out`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PressMotion {
    scale: Transition,
    brightness: Transition,
    pub hovered: bool,
    pub pressed: bool,
    /// Last interaction came from the keyboard, so focus should be drawn.
    pub focus_visible: bool,
    /// Light face: hover and press darken it instead of lighting it up.
    light: bool,
    pub reduced_motion: bool,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PressFrame {
    pub scale: f32,
    pub brightness: f32,
    /// Light face rather than the dark one.
    pub light: bool,
    pub animating: bool,
}

impl PressMotion {
    pub fn new() -> Self {
        Self {
            scale: Transition::new(1.0),
            brightness: Transition::new(1.0),
            hovered: false,
            pressed: false,
            focus_visible: false,
            light: false,
            reduced_motion: false,
        }
    }

    pub fn frame(&self, now: Instant) -> PressFrame {
        PressFrame {
            scale: self.scale.value(now),
            brightness: self.brightness.value(now),
            light: self.light,
            animating: self.scale.is_animating(now) || self.brightness.is_animating(now),
        }
    }

    /// Picks the face; call it on every render, before `frame`.
    pub fn set_light(&mut self, light: bool) {
        if self.light != light {
            self.light = light;
            self.brightness.snap(if self.pressed {
                self.pressed_brightness()
            } else {
                self.rest_brightness()
            });
        }
    }

    fn rest_brightness(&self) -> f32 {
        match (self.hovered, self.light) {
            (false, _) => 1.0,
            (true, false) => 1.1,
            (true, true) => 0.95,
        }
    }

    fn pressed_brightness(&self) -> f32 {
        if self.light { 0.9 } else { 0.95 }
    }

    pub fn set_hovered(&mut self, hovered: bool) -> bool {
        if self.hovered == hovered {
            return false;
        }
        self.hovered = hovered;
        if !self.pressed {
            self.brightness
                .animate_to(self.rest_brightness(), ms(300), Easing::SPRINGY);
        }
        true
    }

    pub fn press(&mut self) -> bool {
        if self.pressed {
            return false;
        }
        self.pressed = true;
        let fast = ms(100);
        if !self.reduced_motion {
            self.scale.animate_to(PRESS_SCALE, fast, Easing::EASE_OUT);
        }
        self.brightness
            .animate_to(self.pressed_brightness(), fast, Easing::EASE_OUT);
        true
    }

    pub fn release(&mut self) -> bool {
        if !self.pressed {
            return false;
        }
        self.pressed = false;
        let slow = ms(300);
        self.scale.animate_to(1.0, slow, Easing::SPRINGY);
        self.brightness
            .animate_to(self.rest_brightness(), slow, Easing::SPRINGY);
        true
    }
}

impl PressFrame {
    /// The face's gradient, top then bottom, with `brightness` applied.
    pub fn face(&self) -> (Hsla, Hsla) {
        let (top, bottom) = if self.light {
            (0xffffff, 0xe5e5e5)
        } else {
            (0x353535, 0x272727)
        };
        let shade = |hex| brighten(gpui::rgb(hex), self.brightness);
        (shade(top), shade(bottom))
    }

    /// The 1px ring around the face.
    pub fn hairline(&self) -> Hsla {
        let edge = if self.light { 0xffffff } else { 0x000000 };
        brighten(rgb_a(edge, 0.9), self.brightness)
    }

    /// What is written on the face, before `brightness`: `text-neutral-50`, or
    /// `text-neutral-900` on the light one.
    pub fn ink(&self) -> u32 {
        if self.light { 0x171717 } else { 0xfafafa }
    }

    /// The label colour. CSS `filter: brightness()` dims the label too.
    pub fn text(&self) -> Hsla {
        brighten(gpui::rgb(self.ink()), self.brightness)
    }
}

pub(crate) fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// `rgb(r g b / a)` from a `0xRRGGBB` hex and an alpha.
pub(crate) fn rgb_a(hex: u32, alpha: f32) -> Hsla {
    let mut c = gpui::rgb(hex);
    c.a = alpha;
    c.into()
}

/// Multiplies a colour's RGB channels, like CSS `filter: brightness()`.
pub(crate) fn brighten(color: impl Into<Hsla>, amount: f32) -> Hsla {
    let mut c = Rgba::from(color.into());
    c.r = (c.r * amount).min(1.0);
    c.g = (c.g * amount).min(1.0);
    c.b = (c.b * amount).min(1.0);
    c.into()
}

/// One layer of a CSS `box-shadow`.
pub(crate) fn shadow(
    x: f32,
    y: f32,
    blur: f32,
    spread: f32,
    color: Hsla,
    inset: bool,
) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(x), px(y)),
        // GPUI blurs with `blur_radius` as the Gaussian sigma; a CSS blur radius is 2 sigma.
        blur_radius: px(blur / 2.0),
        spread_radius: px(spread),
        inset,
    }
}

/// `bounds` scaled by `scale` around its centre.
pub(crate) fn scale_bounds(bounds: Bounds<Pixels>, scale: f32) -> Bounds<Pixels> {
    let w = bounds.size.width * scale;
    let h = bounds.size.height * scale;
    Bounds {
        origin: point(
            bounds.origin.x + (bounds.size.width - w) * 0.5,
            bounds.origin.y + (bounds.size.height - h) * 0.5,
        ),
        size: gpui::size(w, h),
    }
}

/// Focus ring: `ring-2 ring-offset-2`, drawn outside the surface.
pub(crate) fn paint_focus_ring(
    bounds: Bounds<Pixels>,
    radius: Pixels,
    ring: Hsla,
    offset_color: Hsla,
    window: &mut Window,
) {
    let radii = Corners::all(radius);
    window.paint_drop_shadows(
        bounds,
        radii,
        &[
            shadow(0.0, 0.0, 0.0, 4.0, ring, false),
            shadow(0.0, 0.0, 0.0, 2.0, offset_color, false),
        ],
    );
}

/// Paints the graded Evil Buttons surface into `bounds`: one gradient, one hairline.
pub(crate) fn paint_graded_surface(
    bounds: Bounds<Pixels>,
    frame: PressFrame,
    radius: Pixels,
    window: &mut Window,
) {
    let bounds = scale_bounds(bounds, frame.scale);
    let radii = Corners::all(radius * frame.scale);
    // GPUI keeps a spread shadow's corners as they are; CSS rounds them more.
    window.paint_drop_shadows(
        bounds.dilate(px(1.0)),
        Corners::all(radius * frame.scale + px(1.0)),
        &[shadow(0.0, 0.0, 0.0, 0.0, frame.hairline(), false)],
    );
    let (top, bottom) = frame.face();
    window.paint_quad(quad(
        bounds,
        radii,
        linear_gradient(
            180.0,
            linear_color_stop(top, 0.0),
            linear_color_stop(bottom, 1.0),
        ),
        px(0.0),
        transparent_black(),
        Default::default(),
    ));
}

/// Press-scales a button's content the way CSS `scale()` would.
///
/// GPUI can't transform elements, so `content(1.0)` is laid out invisibly to
/// give the button its size, and `content(scale)` (label/icon sizes multiplied
/// by `scale`) is drawn centred on top. Keep `content` cheap: it runs twice.
pub(crate) fn scaled_content(scale: f32, content: impl Fn(f32) -> gpui::AnyElement) -> gpui::Div {
    use gpui::{ParentElement, Styled, div};
    div()
        .relative()
        .child(div().invisible().child(content(1.0)))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .bottom_0()
                .flex()
                .items_center()
                .justify_center()
                .child(content(scale)),
        )
}
