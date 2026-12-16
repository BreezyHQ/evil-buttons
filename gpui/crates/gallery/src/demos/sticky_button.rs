use evilbuttons::StickyButton;
use gpui::{AnyElement, IntoElement, rgb, rgba};

use super::{Demo, Theme, id, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "sticky-button",
    variants: &["default", "clingy", "subtle"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("sticky-button", variant);
    // shadcn's --border for the docs theme.
    let border: gpui::Hsla = if theme.is_dark() {
        rgba(0xffffff1a).into()
    } else {
        rgb(0xe5e5e5).into()
    };
    let button = |label: &str| {
        StickyButton::new(id.clone(), label.to_string())
            .background(theme.background())
            .foreground(theme.foreground())
            .border_color(border)
    };
    Some(match variant {
        "default" => button("Deploy Doom").into_any_element(),
        "clingy" => button("Can't Escape")
            .radius(220.0)
            .strength(0.7)
            .parallax(0.6)
            .into_any_element(),
        "subtle" => button("Barely Sticky")
            .radius(60.0)
            .strength(0.25)
            .parallax(0.2)
            .tilt(0.0)
            .into_any_element(),
        "live" => button(&prop_str("label", "Try to Click"))
            .radius(prop_f32("radius", 120.0))
            .strength(prop_f32("strength", 0.45))
            .parallax(prop_f32("parallax", 0.35))
            .tilt(prop_f32("tilt", 8.0))
            .into_any_element(),
        _ => return None,
    })
}
