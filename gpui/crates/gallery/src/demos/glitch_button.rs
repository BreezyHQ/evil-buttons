use evilbuttons::{GlitchButton, GlitchTrigger};
use gpui::{AnyElement, IntoElement, rgb};
use std::time::Duration;

use super::{Demo, MONO, Theme, id, prop_bool, prop_color, prop_f32, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "glitch-button",
    variants: &[
        "default",
        "toxic",
        "overload",
        "auto",
        "always",
        "clean-pill",
    ],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("glitch-button", variant);
    let button = match variant {
        "default" => GlitchButton::new(id, "DEPLOY DOOM"),
        "toxic" => GlitchButton::new(id, "BIOHAZARD").colors(rgb(0xa3e635), rgb(0xf472b6)),
        "overload" => GlitchButton::new(id, "OVERLOAD")
            .intensity(2.5)
            .glitch_duration(Duration::from_millis(600)),
        "auto" => GlitchButton::new(id, "SIGNAL DRIFT")
            .trigger(GlitchTrigger::Auto)
            .glitch_interval(Duration::from_millis(1400)),
        "always" => GlitchButton::new(id, "SIGNAL LOST").trigger(GlitchTrigger::Always),
        "clean-pill" => GlitchButton::new(id, "SMOOTH")
            .scanlines(false)
            .radius(9999.0),
        "live" => {
            let (a, b) = if theme.is_dark() {
                (rgb(0xef4444), rgb(0x22d3ee))
            } else {
                (rgb(0xdc2626), rgb(0x0891b2))
            };
            let trigger = match prop_str("trigger", "hover").as_ref() {
                "auto" => GlitchTrigger::Auto,
                "always" => GlitchTrigger::Always,
                _ => GlitchTrigger::Hover,
            };
            GlitchButton::new(id, prop_str("label", "Launch"))
                .glitch_interval(prop_ms("glitchInterval", 3500))
                .glitch_duration(prop_ms("glitchDuration", 450))
                .colors(
                    prop_color("channelA", a.into()),
                    prop_color("channelB", b.into()),
                )
                .intensity(prop_f32("intensity", 1.0))
                .trigger(trigger)
                .scanlines(prop_bool("scanlines", true))
        }
        _ => return None,
    };
    Some(button.font_family(MONO).into_any_element())
}
