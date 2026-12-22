use evilbuttons::CooldownButton;
use gpui::{AnyElement, IntoElement, SharedString};
use std::time::Duration;

use super::{Demo, Theme, id, prop_bool, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "cooldown-button",
    variants: &["default", "longer-leash"],
    render,
};

const TAUNTS: [&str; 5] = [
    "Patience.",
    "Again? Wait.",
    "Not so fast.",
    "Cool it.",
    "Hold your horses.",
];

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("cooldown-button", variant);
    Some(match variant {
        "default" => CooldownButton::new(id).label("Send it").into_any_element(),
        "longer-leash" => CooldownButton::new(id)
            .label("Refresh")
            .cooldown(Duration::from_millis(5000))
            .taunts(["Nope.", "Still waiting.", "Touch grass."])
            .into_any_element(),
        "live" => {
            // `taunts: listFolder([...])`: a folder of `item1…item5`; empty items are dropped.
            let taunts: Vec<SharedString> = TAUNTS
                .iter()
                .enumerate()
                .map(|(i, default)| {
                    let key = format!("item{}", i + 1);
                    let fallback = prop_str(&key, default);
                    prop_str(&format!("taunts.{key}"), &fallback)
                })
                .filter(|t| !t.trim().is_empty())
                .collect();
            CooldownButton::new(id)
                .label(prop_str("label", "Send it"))
                .cooldown(prop_ms("cooldown", 3000))
                .show_countdown(prop_bool("showCountdown", true))
                .taunts(taunts)
                .into_any_element()
        }
        _ => return None,
    })
}
