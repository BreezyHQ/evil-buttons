use evilbuttons::MinecraftButton;
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "minecraft-button",
    variants: &["default"],
    render,
};

/// Bundled in `assets/fonts` (SIL Open Font License).
const PIXEL: &str = "Pixelify Sans";

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("minecraft-button", variant);
    Some(match variant {
        "default" => MinecraftButton::new(id)
            .font_family(PIXEL)
            .into_any_element(),
        // `sound` from the DialKit panel has no GPUI equivalent (no audio), so it's ignored.
        "live" => MinecraftButton::new(id)
            .font_family(PIXEL)
            .label(prop_str("label", "Singleplayer"))
            .taps_per_stage(prop_f32("tapsPerStage", 5.0).round().max(1.0) as u32)
            .stages(prop_f32("stages", 4.0).round().max(1.0) as u32)
            .into_any_element(),
        _ => return None,
    })
}
