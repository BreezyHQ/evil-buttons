use evilbuttons::CookieButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "cookie-button",
    variants: &["default", "custom-labels"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = CookieButton::new(id("cookie-button", variant));
    let button = match variant {
        "default" => button.reset_after(Duration::from_millis(3000)),
        "custom-labels" => button
            .label("Eat the cookie")
            .accepted_label("Yum")
            .reset_after(Duration::from_millis(3000)),
        "live" => button
            .label(prop_str("label", "Accept cookies"))
            .accepted_label(prop_str("acceptedLabel", "We see you now"))
            .reset_after(prop_ms("resetAfter", 3000)),
        _ => return None,
    };
    Some(button.into_any_element())
}
