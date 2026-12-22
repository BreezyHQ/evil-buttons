use evilbuttons::MinimalButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_bool, prop_str};

pub const DEMO: Demo = Demo {
    slug: "minimal-button",
    variants: &["default", "no-arrow"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("minimal-button", variant);
    Some(match variant {
        "default" => MinimalButton::new(id, "Browse components").into_any_element(),
        "no-arrow" => MinimalButton::new(id, "Save draft")
            .arrow(false)
            .into_any_element(),
        "live" => MinimalButton::new(id, prop_str("label", "Apply"))
            .arrow(prop_bool("arrow", true))
            .into_any_element(),
        _ => return None,
    })
}
