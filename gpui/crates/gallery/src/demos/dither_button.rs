use evilbuttons::DitherButton;
use gpui::{AnyElement, IntoElement, rgb};

use super::{Demo, MONO, Theme, id, prop_color, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "dither-button",
    variants: &["default", "pill", "hot-pink", "chip", "chunky", "fine"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("dither-button", variant);
    let (fg, bg) = (theme.foreground(), theme.background());
    // `border-foreground bg-background text-foreground`; the knockout is the page background.
    let base = |label: &str| {
        DitherButton::new(id.clone(), label.to_string())
            .colors(fg, bg)
            .knockout(bg)
            .font_family(MONO)
    };
    let button = match variant {
        "default" => base("Deploy Doom"),
        "pill" => base("Press Start")
            .colors(rgb(0x10b981), bg)
            .radius(9999.0)
            .padding(40.0, 12.0)
            .letter_spacing(0.1)
            .dither_color(rgb(0x10b981))
            .dither_opacity(0.5),
        "hot-pink" => base("Synthwave")
            .colors(rgb(0xf472b6), rgb(0x1e1b4b))
            .radius(0.0)
            .dither_color(rgb(0xf472b6))
            .dither_opacity(0.5),
        "chip" => base("v0.1.0")
            .border_width(1.0)
            .padding(12.0, 4.0)
            .text_size(12.0, 16.0),
        "chunky" => base("Boss Mode").dither_size(10.0),
        "fine" => base("Hi-Res").dither_size(2.0).dither_opacity(0.7),
        "live" => {
            let dither = if theme.is_dark() {
                rgb(0xa3a3a3)
            } else {
                rgb(0x737373)
            };
            base(&prop_str("label", "Run It"))
                .dither_color(prop_color("ditherColor", dither.into()))
                .dither_opacity(prop_f32("ditherOpacity", 1.0))
                .dither_size(prop_f32("ditherSize", 4.0))
        }
        _ => return None,
    };
    Some(button.into_any_element())
}
