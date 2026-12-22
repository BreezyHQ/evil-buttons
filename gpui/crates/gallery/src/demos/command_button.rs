use evilbuttons::CommandButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_bool, prop_str};

pub const DEMO: Demo = Demo {
    slug: "command-button",
    variants: &["default", "three-keys", "named-keys", "no-keycaps"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("command-button", variant);
    Some(match variant {
        "default" => CommandButton::new(id)
            .shortcut("mod+s")
            .label("Save")
            .into_any_element(),
        "three-keys" => CommandButton::new(id)
            .shortcut("mod+shift+p")
            .label("Command palette")
            .into_any_element(),
        "named-keys" => CommandButton::new(id)
            .shortcut("mod+enter")
            .label("Send")
            .into_any_element(),
        "no-keycaps" => CommandButton::new(id)
            .shortcut("alt+n")
            .show_shortcut(false)
            .label("New file")
            .into_any_element(),
        "live" => CommandButton::new(id)
            .label(prop_str("label", "Save"))
            .shortcut(prop_str("shortcut", "mod+s"))
            .show_shortcut(prop_bool("showShortcut", true))
            .prevent_default(prop_bool("preventDefault", true))
            .into_any_element(),
        _ => return None,
    })
}
