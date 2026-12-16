use evilbuttons::{FrameButton, FrameButtonVariant};
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_bool, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "frame-button",
    variants: &["default", "secondary", "outline", "glow"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let button = |label: &str| {
        FrameButton::new(id("frame-button", variant), label.to_string()).dark(theme.is_dark())
    };
    Some(match variant {
        // The docs hero / landing preview: DialKit defaults.
        "default" => button("Deploy").into_any_element(),
        "secondary" => button("Get Started")
            .variant(FrameButtonVariant::Secondary)
            .into_any_element(),
        "outline" => button("Get Started")
            .variant(FrameButtonVariant::Outline)
            .into_any_element(),
        "glow" => button("Engage")
            .variant(FrameButtonVariant::Outline)
            .glow(true)
            .hover_offset(8.0)
            .into_any_element(),
        "live" => {
            let variant = match prop_str("variant", "default").as_ref() {
                "secondary" => FrameButtonVariant::Secondary,
                "outline" => FrameButtonVariant::Outline,
                _ => FrameButtonVariant::Default,
            };
            button(&prop_str("label", "Deploy"))
                .variant(variant)
                .glow(prop_bool("glow", false))
                .marker_size(prop_f32("size", 14.0))
                .offset(prop_f32("offset", 6.0))
                .hover_offset(prop_f32("hoverOffset", 5.0))
                .into_any_element()
        }
        _ => return None,
    })
}
