use evilbuttons::EvilEyeButton;
use gpui::{AnyElement, IntoElement, rgb};

use super::{Demo, Theme, id, prop_bool, prop_color, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "evil-eye-button",
    variants: &["default"],
    render,
};

/// A prop from the DialKit `eye` folder, flattened either as `eye.<key>` or `<key>`.
fn eye_f32(key: &str, default: f32) -> f32 {
    prop_f32(&format!("eye.{key}"), prop_f32(key, default))
}

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("evil-eye-button", variant);
    Some(match variant {
        "default" => EvilEyeButton::new(id).label("I see you").into_any_element(),
        "live" => EvilEyeButton::new(id)
            .label(prop_str("label", "I see you"))
            .blink(prop_bool("blink", true))
            .eye_color(prop_color(
                "eye.eyeColor",
                prop_color("eyeColor", rgb(0xff6f37).into()),
            ))
            .intensity(eye_f32("intensity", 1.3))
            .pupil_size(eye_f32("pupilSize", 0.62))
            .iris_width(eye_f32("irisWidth", 0.22))
            .glow_intensity(eye_f32("glowIntensity", 0.5))
            .scale(eye_f32("scale", 1.7))
            .noise_scale(eye_f32("noiseScale", 0.8))
            .pupil_follow(eye_f32("pupilFollow", 0.8))
            .flame_speed(eye_f32("flameSpeed", 0.8))
            .into_any_element(),
        _ => return None,
    })
}
