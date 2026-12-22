use evilbuttons::{RealisticSwitch, RealisticSwitchSize, RealisticSwitchTone};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px, rgb};

use super::{Demo, Theme, id, prop_bool, prop_color, prop_str};

pub const DEMO: Demo = Demo {
    slug: "realistic-switch",
    variants: &["default", "colors", "sizes"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let slug = "realistic-switch";
    // The docs follow the page theme (`tone="auto"` in the React original).
    let tone = if theme.is_dark() {
        RealisticSwitchTone::Dark
    } else {
        RealisticSwitchTone::Light
    };
    let switch = |n: &str| RealisticSwitch::new(format!("{}-{n}", id(slug, variant))).tone(tone);
    let row = || div().flex().items_center().gap(px(24.0));
    Some(match variant {
        "default" => switch("0").size(RealisticSwitchSize::Lg).into_any_element(),
        "colors" => row()
            .child(
                switch("red")
                    .size(RealisticSwitchSize::Lg)
                    .default_checked(true),
            )
            .child(
                switch("blue")
                    .size(RealisticSwitchSize::Lg)
                    .color(rgb(0x1f6feb))
                    .default_checked(true),
            )
            .child(
                switch("white")
                    .size(RealisticSwitchSize::Lg)
                    .color(rgb(0xf5f5f5))
                    .mark_color(rgb(0x2a2a2a))
                    .illuminated(false),
            )
            .into_any_element(),
        "sizes" => row()
            .items_center()
            .child(switch("sm").size(RealisticSwitchSize::Sm))
            .child(switch("default"))
            .child(switch("lg").size(RealisticSwitchSize::Lg))
            .into_any_element(),
        // `sound` from the DialKit panel has no GPUI equivalent (no audio), so it's ignored.
        "live" => switch("live")
            .color(prop_color("color", rgb(0xe1261c).into()))
            .mark_color(prop_color("markColor", rgb(0xffffff).into()))
            .tone(match prop_str("tone", "auto").as_ref() {
                "light" => RealisticSwitchTone::Light,
                "dark" => RealisticSwitchTone::Dark,
                _ => tone,
            })
            .illuminated(prop_bool("illuminated", true))
            .default_checked(prop_bool("defaultChecked", false))
            .size(match prop_str("size", "lg").as_ref() {
                "sm" => RealisticSwitchSize::Sm,
                "default" => RealisticSwitchSize::Default,
                _ => RealisticSwitchSize::Lg,
            })
            .into_any_element(),
        _ => return None,
    })
}
