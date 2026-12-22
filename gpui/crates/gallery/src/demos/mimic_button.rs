use evilbuttons::MimicButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "mimic-button",
    variants: &["default", "custom-labels"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = MimicButton::new(id("mimic-button", variant));
    let button = match variant {
        "default" => button,
        "custom-labels" => button.label("Free candy").fed_label("Burp"),
        "live" => button
            .label(prop_str("label", "Just a button"))
            .fed_label(prop_str("fedLabel", "Delicious"))
            .reset_after(prop_ms("resetAfter", 1600)),
        _ => return None,
    };
    Some(button.into_any_element())
}
