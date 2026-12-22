use evilbuttons::CopyButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, MONO, Theme, id, prop_bool, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "copy-button",
    variants: &["default", "custom-labels", "secret"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("copy-button", variant);
    let (fg, bg) = (theme.foreground(), theme.background());
    Some(match variant {
        "default" => CopyButton::new(id, "cargo add evilbuttons")
            .value_font(MONO)
            .chip_colors(fg, bg)
            .into_any_element(),
        "custom-labels" => CopyButton::new(
            id,
            "git clone https://github.com/radiumcoders/Evil-Buttons.git",
        )
        .copy_label("Copy clone URL")
        .copied_label("Clone URL copied")
        .value_font(MONO)
        .chip_colors(fg, bg)
        .into_any_element(),
        "secret" => CopyButton::new(id, "sk_live_51Hx9example")
            .copy_label("Copy API key")
            .copied_label("API key copied")
            .show_value(false)
            .timeout(Duration::from_millis(3000))
            .into_any_element(),
        "live" => CopyButton::new(id, prop_str("value", "cargo add evilbuttons"))
            .copy_label(prop_str("copyLabel", "Copy"))
            .copied_label(prop_str("copiedLabel", "Copied"))
            .timeout(prop_ms("timeout", 1500))
            .show_value(prop_bool("showValue", true))
            .value_font(MONO)
            .chip_colors(fg, bg)
            .into_any_element(),
        _ => return None,
    })
}
