use evilbuttons::GetButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "get-button",
    variants: &["default", "custom-labels"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = GetButton::new(id("get-button", variant));
    let button = match variant {
        "default" => button.reset_after(Duration::from_millis(2500)),
        "custom-labels" => button
            .label("Install")
            .open_label("Launch")
            .reset_after(Duration::from_millis(2500)),
        "live" => button
            .label(prop_str("label", "GET"))
            .open_label(prop_str("openLabel", "OPEN"))
            .duration(prop_ms("duration", 3200))
            .reset_after(prop_ms("resetAfter", 2500)),
        _ => return None,
    };
    Some(button.into_any_element())
}
