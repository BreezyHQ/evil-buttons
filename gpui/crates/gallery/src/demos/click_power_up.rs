use evilbuttons::ClickPowerUp;
use gpui::{AnyElement, IntoElement, rgb};
use std::time::Duration;

use super::{Demo, Theme, id, prop_color, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "click-power-up",
    variants: &["default", "custom-accent"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("click-power-up", variant);
    let button = |label: &str| {
        ClickPowerUp::new(id.clone(), label.to_string())
            .background(theme.background())
            .foreground(theme.foreground())
    };
    Some(match variant {
        "default" => button("Deploy Doom").into_any_element(),
        "custom-accent" => button("Overdrive")
            .accent_color(rgb(0xf59e0b))
            .tap_duration(Duration::from_millis(900))
            .into_any_element(),
        "live" => button(&prop_str("label", "Doom"))
            .tap_duration(prop_ms("tapDuration", 500))
            .accent_color(prop_color("accentColor", rgb(0x2cd4bd).into()))
            .into_any_element(),
        _ => return None,
    })
}
