use evilbuttons::StarThiefButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, MONO, Theme, id, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "star-thief-button",
    variants: &["default", "without-a-count", "already-starred"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("star-thief-button", variant);
    let button = StarThiefButton::new(id).count_font(MONO);
    let button = match variant {
        "default" => button.count(4269),
        "without-a-count" => button.label("Star this repo"),
        "already-starred" => button.label("Starred").count(128).default_starred(true),
        "live" => button
            .label(prop_str("label", "Star on GitHub"))
            .count(prop_f32("count", 4269.0).max(0.0).round() as u64),
        _ => return None,
    };
    Some(button.into_any_element())
}
