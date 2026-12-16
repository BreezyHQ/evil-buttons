use evilbuttons::TrollButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_f32, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "troll-button",
    variants: &["default", "stubborn"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("troll-button", variant);
    Some(match variant {
        "default" => TrollButton::new(id).label("Click Me").into_any_element(),
        "stubborn" => TrollButton::new(id)
            .label("Never")
            .give_up_after(Duration::from_millis(8000))
            .range(220.0)
            .flee_radius(90.0)
            .surrender_label("Okay, you win")
            .into_any_element(),
        "live" => TrollButton::new(id)
            .label(prop_str("label", "Click Me"))
            .surrender_label(prop_str("surrenderLabel", "Fine, click me"))
            .give_up_after(prop_ms("giveUpAfter", 3500))
            .flee_radius(prop_f32("fleeRadius", 56.0))
            .range(prop_f32("range", 140.0))
            .reset_after(prop_ms("resetAfter", 1500))
            .into_any_element(),
        _ => return None,
    })
}
