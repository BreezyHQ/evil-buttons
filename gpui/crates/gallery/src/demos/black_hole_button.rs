use evilbuttons::BlackHoleButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "black-hole-button",
    variants: &["default", "custom-labels"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = BlackHoleButton::new(id("black-hole-button", variant));
    let button = match variant {
        "default" => button,
        "custom-labels" => button.label("Close account").gone_label("What account?"),
        "live" => button
            .label(prop_str("label", "Delete forever"))
            .gone_label(prop_str("goneLabel", "Gone"))
            .reset_after(prop_ms("resetAfter", 1500)),
        _ => return None,
    };
    Some(button.into_any_element())
}
