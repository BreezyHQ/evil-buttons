use evilbuttons::{RevealButton, RevealButtonMode, RevealButtonVariant};
use gpui::{AnyElement, IntoElement};

use super::{Demo, MONO, Theme, id, prop_str};

pub const DEMO: Demo = Demo {
    slug: "reveal-button",
    variants: &["default", "toggle", "light", "dark"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("reveal-button", variant);
    let docs = |button: RevealButton| {
        button
            .secret("sk_live_abc123_xQ4z9")
            .masked_value("sk_live_•••••••")
            .value_font(MONO)
    };
    Some(match variant {
        "default" => docs(RevealButton::new(id)).into_any_element(),
        "dark" => docs(RevealButton::new(id))
            .variant(RevealButtonVariant::Dark)
            .into_any_element(),
        "toggle" => docs(RevealButton::new(id))
            .mode(RevealButtonMode::Toggle)
            .label("API Key")
            .hidden_label("API Key")
            .into_any_element(),
        "light" => docs(RevealButton::new(id))
            .variant(RevealButtonVariant::Light)
            .into_any_element(),
        "live" => RevealButton::new(id)
            .label(prop_str("label", "Reveal"))
            .hidden_label(prop_str("hiddenLabel", "Hidden"))
            .masked_value(prop_str("maskedValue", "•••• •••• ••••"))
            .secret(prop_str("secret", "sk_live_••••_9xQ4"))
            .mode(match prop_str("revealMode", "hold").as_ref() {
                "toggle" => RevealButtonMode::Toggle,
                _ => RevealButtonMode::Hold,
            })
            .variant(match prop_str("variant", "auto").as_ref() {
                "dark" => RevealButtonVariant::Dark,
                "light" => RevealButtonVariant::Light,
                _ => RevealButtonVariant::Auto,
            })
            .value_font(MONO)
            .into_any_element(),
        _ => return None,
    })
}
