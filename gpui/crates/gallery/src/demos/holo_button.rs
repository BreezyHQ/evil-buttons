use evilbuttons::HoloButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "holo-button",
    variants: &["default", "lying-flat"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = HoloButton::new(id("holo-button", variant));
    let button = match variant {
        "default" => button,
        "lying-flat" => button.label("Certified").tilt(0.0),
        "live" => button
            .label(prop_str("label", "Authentic"))
            .tilt(prop_f32("tilt", 14.0)),
        _ => return None,
    };
    Some(button.into_any_element())
}
