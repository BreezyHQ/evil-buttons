use evilbuttons::DemonicButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "demonic-button",
    variants: &["default", "quick-summon"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("demonic-button", variant);
    let button = match variant {
        "default" => DemonicButton::new(id).label("Corrupt the World"),
        "quick-summon" => DemonicButton::new(id)
            .hold_duration(Duration::from_millis(900))
            .label("Sell Soul"),
        "live" => DemonicButton::new(id)
            .label(prop_str("label", "Corrupt the World"))
            .hold_duration(prop_ms("holdDuration", 2200)),
        _ => return None,
    };
    Some(button.into_any_element())
}
