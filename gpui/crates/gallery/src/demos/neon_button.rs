use evilbuttons::NeonButton;
use gpui::{AnyElement, IntoElement, rgb};

use super::{Demo, Theme, id, prop_color, prop_str};

pub const DEMO: Demo = Demo {
    slug: "neon-button",
    variants: &["default", "another-gas", "which-letters-die"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = NeonButton::new(id("neon-button", variant));
    let button = match variant {
        "default" => button,
        "another-gas" => button.label("OPEN").color(rgb(0x18e0ff)).dead([0]),
        "which-letters-die" => button.label("SLAUGHTER").color(rgb(0x8dff3a)).dead([0]),
        "live" => button
            .label(prop_str("label", "HELLO"))
            .color(prop_color("color", rgb(0xff2d55).into())),
        _ => return None,
    };
    Some(button.into_any_element())
}
