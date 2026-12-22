use evilbuttons::{SlideToDetonate, SlideToDetonateVariant};
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "slide-to-detonate",
    variants: &["default", "dark", "light", "heavy-fuse", "locked", "floaty"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("slide-to-detonate", variant);
    let slider = SlideToDetonate::new(id).label("Slide to detonate");
    Some(match variant {
        "default" => slider.into_any_element(),
        "dark" => slider
            .variant(SlideToDetonateVariant::Dark)
            .into_any_element(),
        "light" => slider
            .variant(SlideToDetonateVariant::Light)
            .into_any_element(),
        "heavy-fuse" => slider
            .label("Push through")
            .resistance(0.85)
            .into_any_element(),
        "locked" => slider.smoothness(0.0).resistance(0.0).into_any_element(),
        "floaty" => slider.smoothness(0.9).into_any_element(),
        "live" => slider
            .label(prop_str("label", "Slide to detonate"))
            .threshold(prop_f32("threshold", 0.9))
            .resistance(prop_f32("resistance", 0.35))
            .smoothness(prop_f32("smoothness", 0.4))
            .variant(match prop_str("variant", "auto").as_ref() {
                "dark" => SlideToDetonateVariant::Dark,
                "light" => SlideToDetonateVariant::Light,
                _ => SlideToDetonateVariant::Auto,
            })
            .reset_after(prop_ms("resetAfter", 1600))
            .into_any_element(),
        _ => return None,
    })
}
