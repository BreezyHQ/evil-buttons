use evilbuttons::VoodooButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "voodoo-button",
    variants: &["default", "one-pin-per-label"],
    render,
};

const LABELS: [&str; 3] = ["Stick a pin in it", "Ow.", "Please stop."];

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = VoodooButton::new(id("voodoo-button", variant));
    let button = match variant {
        "default" => button,
        "one-pin-per-label" => button
            .labels(["Do it", "Harder", "Again", "One more", "Last one"])
            .cursed_label("It is done"),
        "live" => button
            .labels(
                LABELS
                    .iter()
                    .enumerate()
                    .map(|(i, label)| prop_str(&format!("labels.item{}", i + 1), label))
                    .filter(|label| !label.is_empty())
                    .collect::<Vec<_>>(),
            )
            .cursed_label(prop_str("cursedLabel", "Cursed"))
            .reset_after(prop_ms("resetAfter", 1800)),
        _ => return None,
    };
    Some(button.into_any_element())
}
