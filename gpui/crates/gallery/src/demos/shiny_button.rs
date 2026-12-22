use evilbuttons::ShinyButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "shiny-button",
    variants: &["default", "slow"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("shiny-button", variant);
    Some(match variant {
        "default" => ShinyButton::new(id, "Deploy Doom").into_any_element(),
        "slow" => ShinyButton::new(id, "Polish")
            .shine_duration(Duration::from_millis(1200))
            .into_any_element(),
        "live" => ShinyButton::new(id, prop_str("label", "Search"))
            .shine_duration(prop_ms("shineDuration", 650))
            .into_any_element(),
        _ => return None,
    })
}
