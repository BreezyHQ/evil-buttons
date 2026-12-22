use evilbuttons::{HighlightButton, HighlightButtonVariant};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use super::{Demo, Theme, id, prop_bool, prop_color, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "highlight-button",
    variants: &["default", "secondary", "outline", "custom-colors"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let slug = "highlight-button";
    let dark = theme.is_dark();
    let button = |name: &str, label: &'static str, v: HighlightButtonVariant| {
        HighlightButton::new(id(slug, name), label)
            .variant(v)
            .dark(dark)
    };
    Some(match variant {
        "default" => {
            button(variant, "Hover Me", HighlightButtonVariant::Default).into_any_element()
        }
        "secondary" => {
            button(variant, "Click Me", HighlightButtonVariant::Secondary).into_any_element()
        }
        "outline" => button(variant, "Outline", HighlightButtonVariant::Outline).into_any_element(),
        "custom-colors" => {
            let glow = |name: &str, label: &'static str, color: u32| {
                button(name, label, HighlightButtonVariant::Outline)
                    .highlight_color(rgba((color << 8) | 0x4d))
                    .border_color(rgb(color))
            };
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap(px(16.0))
                .child(glow("custom-colors/blue", "Blue Glow", 0x3b82f6))
                .child(glow("custom-colors/purple", "Purple Glow", 0xa855f7))
                .child(glow("custom-colors/green", "Green Glow", 0x22c55e))
                .into_any_element()
        }
        "live" => {
            let variant = match prop_str("variant", "default").as_ref() {
                "secondary" => HighlightButtonVariant::Secondary,
                "outline" => HighlightButtonVariant::Outline,
                _ => HighlightButtonVariant::Default,
            };
            let mut button =
                HighlightButton::new(id(slug, variant_name(variant)), prop_str("label", "Send"))
                    .variant(variant)
                    .dark(dark)
                    .highlight_size(prop_f32("highlightSize", 90.0));
            // Off = the component's text-colour-derived defaults.
            if prop_bool("customColors", false) {
                button = button
                    .highlight_color(prop_color("highlightColor", rgb(0xa3a3a3).into()))
                    .border_color(prop_color("borderColor", rgb(0xe5e5e5).into()));
            }
            button.into_any_element()
        }
        _ => return None,
    })
}

fn variant_name(variant: HighlightButtonVariant) -> &'static str {
    match variant {
        HighlightButtonVariant::Default => "live",
        HighlightButtonVariant::Secondary => "live/secondary",
        HighlightButtonVariant::Outline => "live/outline",
    }
}
