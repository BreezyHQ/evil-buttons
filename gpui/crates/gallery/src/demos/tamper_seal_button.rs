use evilbuttons::TamperSealButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, MONO, Theme, id, prop_f32, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "tamper-seal-button",
    variants: &["default", "stays-open", "stubborn"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("tamper-seal-button", variant);
    let button = TamperSealButton::new(id).serial_font(MONO);
    Some(match variant {
        "default" => button.into_any_element(),
        "stays-open" => button
            .label("Deploy to production")
            .seal_label("Break seal to deploy")
            .reseal_after(Duration::ZERO)
            .into_any_element(),
        "stubborn" => button
            .label("Wipe database")
            .seal_label("Authorized personnel only")
            .tear_threshold(0.65)
            .into_any_element(),
        "live" => button
            .label(prop_str("label", "Delete project"))
            .seal_label(prop_str("sealLabel", "Peel to unlock"))
            .tear_threshold(prop_f32("tearThreshold", 0.4))
            .reseal_after(prop_ms("resealAfter", 1600))
            .into_any_element(),
        _ => return None,
    })
}
