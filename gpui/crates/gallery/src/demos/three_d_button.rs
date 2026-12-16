use evilbuttons::ThreeDButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_str};

pub const DEMO: Demo = Demo {
    slug: "3d-button",
    variants: &["default", "custom-label"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("3d-button", variant);
    let label = match variant {
        "default" => "Continue".into(),
        "custom-label" => "Open Panel".into(),
        "live" => prop_str("label", "Continue"),
        _ => return None,
    };
    Some(
        ThreeDButton::new(id, label)
            .dark(theme.is_dark())
            .into_any_element(),
    )
}
