use evilbuttons::SubscribeButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_str};

pub const DEMO: Demo = Demo {
    slug: "subscribe-button",
    variants: &["default", "custom-labels", "already-subscribed"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = SubscribeButton::new(id("subscribe-button", variant));
    let button = match variant {
        "default" => button,
        "custom-labels" => button.label("Follow").subscribed_label("Following"),
        "already-subscribed" => button.default_subscribed(true),
        "live" => button
            .label(prop_str("label", "Subscribe"))
            .subscribed_label(prop_str("subscribedLabel", "Subscribed")),
        _ => return None,
    };
    Some(button.into_any_element())
}
