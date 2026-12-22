use evilbuttons::SendButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_bool, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "send-button",
    variants: &["default", "happy-ending"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = SendButton::new(id("send-button", variant));
    let button = match variant {
        "default" => button,
        "happy-ending" => button.leave_on_read(false),
        "live" => button
            .label(prop_str("label", "Send"))
            .ghosted_label(prop_str("ghostedLabel", "Left on read"))
            .leave_on_read(prop_bool("leaveOnRead", true))
            .reset_after(prop_ms("resetAfter", 2000)),
        _ => return None,
    };
    Some(button.into_any_element())
}
