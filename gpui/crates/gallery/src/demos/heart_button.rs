use evilbuttons::HeartButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32};

pub const DEMO: Demo = Demo {
    slug: "heart-button",
    variants: &["default", "heart-alone", "already-liked"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = HeartButton::new(id("heart-button", variant));
    let button = match variant {
        "default" => button.count(999),
        "heart-alone" => button,
        "already-liked" => button.count(42).default_liked(true),
        "live" => button.count(prop_f32("count", 999.0).max(0.0).round() as u64),
        _ => return None,
    };
    Some(button.into_any_element())
}
