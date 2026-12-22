use evilbuttons::SlimeButton;
use gpui::{AnyElement, IntoElement, rgb};

use super::{Demo, Theme, id, prop_color, prop_str};

pub const DEMO: Demo = Demo {
    slug: "slime-button",
    variants: &["default", "other-slimes"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = SlimeButton::new(id("slime-button", variant));
    let button = match variant {
        "default" => button,
        "other-slimes" => button.label("Bubblegum").color(rgb(0xff5fa8)),
        "live" => button
            .label(prop_str("label", "Touch it"))
            .color(prop_color("color", rgb(0x7ed321).into())),
        _ => return None,
    };
    Some(button.into_any_element())
}
