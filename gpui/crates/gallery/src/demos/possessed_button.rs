use evilbuttons::PossessedButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "possessed-button",
    variants: &["default", "another-host"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = PossessedButton::new(id("possessed-button", variant));
    let button = match variant {
        "default" => button,
        "another-host" => button.label("Sign in"),
        "live" => button
            .label(prop_str("label", "Perfectly normal"))
            .hold_for(prop_ms("holdFor", 1100)),
        _ => return None,
    };
    Some(button.into_any_element())
}
