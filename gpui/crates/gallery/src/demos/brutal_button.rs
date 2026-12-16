use evilbuttons::BrutalButton;
use gpui::rgb;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_bool, prop_color, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "brutal-button",
    variants: &["default", "custom"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("brutal-button", variant);
    let ink = theme.foreground();
    Some(match variant {
        "default" => BrutalButton::new(id, "Deploy Doom")
            .color(theme.background())
            .text_color(ink)
            .border(Some(ink))
            .shadow(Some(ink))
            .into_any_element(),
        "custom" => BrutalButton::new(id, "Brutal Doom")
            .color(rgb(0xa3e635))
            .text_color(rgb(0x000000))
            .border(Some(ink))
            .shadow(Some(ink))
            .radius(12.0)
            .into_any_element(),
        "live" => {
            // DialKit's theme palette (`themeColors` on the React site).
            let (bg, fg) = if theme.is_dark() {
                (rgb(0x1a1a1a), rgb(0xfafafa))
            } else {
                (rgb(0xffffff), rgb(0x1a1a1a))
            };
            let border = prop_color("borderColor", fg.into());
            let shadow = prop_color("shadowColor", fg.into());
            BrutalButton::new(id, prop_str("label", "Click Me"))
                .color(prop_color("color", bg.into()))
                .text_color(prop_color("textColor", fg.into()))
                .border(prop_bool("hasBorder", true).then_some(border))
                .shadow(prop_bool("hasShadow", true).then_some(shadow))
                .radius(prop_f32("radius", 0.0))
                .into_any_element()
        }
        _ => return None,
    })
}
