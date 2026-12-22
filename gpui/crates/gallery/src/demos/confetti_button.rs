use evilbuttons::ConfettiButton;
use gpui::{AnyElement, Hsla, IntoElement, rgb};

use super::{Demo, Theme, id, prop_bool, prop_color, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "confetti-button",
    variants: &["default"],
    render,
};

const COLORS: [u32; 6] = [0xfafafa, 0xd4d4d4, 0xa3a3a3, 0x93c5fd, 0xc4b5fd, 0xfcd34d];

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("confetti-button", variant);
    Some(match variant {
        "default" => ConfettiButton::new(id).into_any_element(),
        "live" => ConfettiButton::new(id)
            .label(prop_str("label", "Celebrate"))
            .particle_count(prop_f32("particleCount", 80.0).max(0.0).round() as usize)
            .spread(prop_f32("spread", 64.0))
            .start_velocity(prop_f32("startVelocity", 32.0))
            .icon(prop_bool("icon", true))
            .colors(live_colors(&COLORS))
            .into_any_element(),
        _ => return None,
    })
}

/// DialKit's `colors` folder (`color1`, `color2`, …), flattened as
/// `colors.colorN` (or bare `colorN`). Cleared fields drop out of the list.
fn live_colors(defaults: &[u32]) -> Vec<Hsla> {
    const MISSING: &str = "\u{0}";
    defaults
        .iter()
        .enumerate()
        .filter_map(|(i, &hex)| {
            let fallback: Hsla = rgb(hex).into();
            [format!("colors.color{}", i + 1), format!("color{}", i + 1)]
                .into_iter()
                .find(|key| prop_str(key, MISSING) != MISSING)
                .map_or(Some(fallback), |key| {
                    (!prop_str(&key, "").trim().is_empty()).then(|| prop_color(&key, fallback))
                })
        })
        .collect()
}
