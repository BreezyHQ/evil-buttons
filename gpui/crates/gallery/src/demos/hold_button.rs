use evilbuttons::HoldButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "hold-button",
    variants: &["default", "fast", "slow"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("hold-button", variant);
    Some(match variant {
        "default" => HoldButton::new(id).into_any_element(),
        "fast" => HoldButton::new(id)
            .duration(Duration::from_millis(800))
            .label("Hold to dismiss")
            .success_label("Dismissed")
            .into_any_element(),
        "slow" => HoldButton::new(id)
            .duration(Duration::from_millis(2500))
            .label("Hold to wipe account")
            .success_label("Wiped")
            .into_any_element(),
        "live" => HoldButton::new(id)
            .label(prop_str("label", "Hold to delete"))
            .holding_label(prop_str("holdingLabel", "Keep holding…"))
            .success_label(prop_str("successLabel", "Deleted"))
            .duration(prop_ms("duration", 1500))
            .reset_after(prop_ms("resetAfter", 1400))
            .into_any_element(),
        _ => return None,
    })
}
