use evilbuttons::DoubtButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "doubt-button",
    variants: &["default", "one-doubt", "maximum-dread"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("doubt-button", variant);
    Some(match variant {
        "default" => DoubtButton::new(id)
            .label("Delete everything")
            .into_any_element(),
        "one-doubt" => DoubtButton::new(id)
            .label("Log out")
            .confirmations(["Sure about that?"])
            .success_label("Bye.")
            .into_any_element(),
        "maximum-dread" => DoubtButton::new(id)
            .label("Self destruct")
            .confirmations([
                "Are you sure?",
                "Like, really?",
                "No takebacks.",
                "Think it through.",
                "Final answer?",
                "Going once...",
                "Going twice...",
            ])
            .success_label("Boom.")
            .into_any_element(),
        "live" => {
            // DialKit's `confirmations` folder, flattened as `confirmations.item1`…
            let mut confirmations: Vec<String> = (1..=20)
                .map(|i| prop_str(&format!("confirmations.item{i}"), "").to_string())
                .filter(|s| !s.trim().is_empty())
                .collect();
            if confirmations.is_empty() {
                confirmations = DEFAULT_CONFIRMATIONS
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
            }
            DoubtButton::new(id)
                .label(prop_str("label", "Delete everything"))
                .success_label(prop_str("successLabel", "Too late."))
                .reset_after(prop_ms("resetAfter", 1600))
                .confirmations(confirmations)
                .into_any_element()
        }
        _ => return None,
    })
}

const DEFAULT_CONFIRMATIONS: [&str; 6] = [
    "Are you sure?",
    "Really, truly sure?",
    "There is no undo. Still?",
    "Think of the consequences.",
    "I am obligated to ask again.",
    "Last chance. Absolutely certain?",
];
