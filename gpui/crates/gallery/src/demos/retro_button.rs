use evilbuttons::RetroButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_bool, prop_str};

pub const DEMO: Demo = Demo {
    slug: "retro-button",
    variants: &["default", "stable-release", "disabled"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = RetroButton::new(id("retro-button", variant));
    let button = match variant {
        "default" => button,
        "stable-release" => button.label("OK").crashes(false),
        "disabled" => button.label("Cancel").disabled(true),
        "live" => button
            .label(prop_str("label", "Shut down..."))
            .hung_label(prop_str("hungLabel", "Not responding"))
            .crash_label(prop_str("crashLabel", "Fatal exception 0E"))
            .crashes(prop_bool("crashes", true)),
        _ => return None,
    };
    Some(button.into_any_element())
}
