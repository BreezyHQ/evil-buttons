use evilbuttons::RansomButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_str};

pub const DEMO: Demo = Demo {
    slug: "ransom-button",
    variants: &["default", "longer-demands"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = RansomButton::new(id("ransom-button", variant));
    let button = match variant {
        "default" => button,
        "longer-demands" => button.label("We have the cat"),
        "live" => button.label(prop_str("label", "Pay up")),
        _ => return None,
    };
    Some(button.into_any_element())
}
