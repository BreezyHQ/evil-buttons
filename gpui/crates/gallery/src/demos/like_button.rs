use evilbuttons::{LikeButton, LikeValue};
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32};

pub const DEMO: Demo = Demo {
    slug: "like-button",
    variants: &["default", "already-liked"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = LikeButton::new(id("like-button", variant));
    let button = match variant {
        "default" => button.count(4269),
        "already-liked" => button.count(128).default_value(LikeValue::Like),
        "live" => button.count(prop_f32("count", 4269.0).max(0.0).round() as u64),
        _ => return None,
    };
    Some(button.into_any_element())
}
