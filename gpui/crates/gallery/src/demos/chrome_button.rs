use evilbuttons::{ChromeButton, ChromeButtonSize, ChromeButtonTone};
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_bool, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "chrome-button",
    variants: &["default"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("chrome-button", variant);
    // `tone="auto"` follows the docs theme.
    let auto = if theme.is_dark() {
        ChromeButtonTone::Dark
    } else {
        ChromeButtonTone::Light
    };
    Some(match variant {
        "default" => ChromeButton::new(id).tone(auto).into_any_element(),
        "live" => {
            let tone = match prop_str("tone", "auto").as_ref() {
                "dark" => ChromeButtonTone::Dark,
                "light" => ChromeButtonTone::Light,
                _ => auto,
            };
            let size = match prop_str("size", "default").as_ref() {
                "sm" => ChromeButtonSize::Sm,
                _ => ChromeButtonSize::Default,
            };
            ChromeButton::new(id)
                .label(prop_str("label", "Continue"))
                .tone(tone)
                .size(size)
                .speed(prop_f32("speed", 1.0))
                .interactive(prop_bool("interactive", true))
                .into_any_element()
        }
        _ => return None,
    })
}
