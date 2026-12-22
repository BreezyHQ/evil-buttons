use evilbuttons::ClapButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "clap-button",
    variants: &["default", "fragile-hands"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = ClapButton::new(id("clap-button", variant));
    let button = match variant {
        "default" => button.count(1312).max(20),
        "fragile-hands" => button.count(86).max(5).sore_label("Stop!"),
        "live" => button
            .count(prop_f32("count", 1312.0).max(0.0).round() as u64)
            .max(prop_f32("max", 20.0).max(1.0).round() as u32)
            .sore_label(prop_str("soreLabel", "Ow.")),
        _ => return None,
    };
    Some(button.into_any_element())
}
