use evilbuttons::AddToCartButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "add-to-cart-button",
    variants: &["default", "custom-labels"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = AddToCartButton::new(id("add-to-cart-button", variant));
    let button = match variant {
        "default" => button,
        "custom-labels" => button.label("Buy the thing").added_label("No refunds"),
        "live" => button
            .label(prop_str("label", "Add to cart"))
            .added_label(prop_str("addedLabel", "Added"))
            .reset_after(prop_ms("resetAfter", 1600)),
        _ => return None,
    };
    Some(button.into_any_element())
}
