use evilbuttons::FlipDotButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "flip-dot-button",
    variants: &["default", "bigger-discs"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = FlipDotButton::new(id("flip-dot-button", variant));
    let button = match variant {
        "default" => button,
        "bigger-discs" => button.label("Bus 13").pressed_label("Missed").dot_size(5.0),
        "live" => button
            .label(prop_str("label", "Don't"))
            .pressed_label(prop_str("pressedLabel", "\u{2620}boo\u{2620}"))
            .dot_size(prop_f32("dotSize", 4.0))
            .hold_for(prop_ms("holdFor", 1500)),
        _ => return None,
    };
    Some(button.into_any_element())
}
