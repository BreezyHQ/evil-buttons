use evilbuttons::{AquaButton, AquaButtonVariant};
use gpui::{AnyElement, IntoElement, PathBuilder, Styled, canvas, point, px};

use super::{Demo, Theme, id, prop_str};

pub const DEMO: Demo = Demo {
    slug: "aqua-button",
    variants: &["default", "primary", "secondary", "icon"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("aqua-button", variant);
    let dark = theme.is_dark();
    Some(match variant {
        // The docs hero and the landing carousel's first variant: primary.
        "default" | "primary" => AquaButton::new(id, "Deploy Doom").into_any_element(),
        "secondary" => AquaButton::new(id, "Cancel")
            .variant(AquaButtonVariant::Secondary)
            .dark(dark)
            .into_any_element(),
        "icon" => AquaButton::new(id, "")
            .square(px(36.0))
            .radius(px(6.0))
            .icon(|s| disclosure_triangle(s).into_any_element())
            .into_any_element(),
        "live" => {
            let variant = match prop_str("variant", "primary").as_ref() {
                "secondary" => AquaButtonVariant::Secondary,
                _ => AquaButtonVariant::Primary,
            };
            AquaButton::new(id, prop_str("label", "Deploy Doom"))
                .variant(variant)
                .dark(dark)
                .into_any_element()
        }
        _ => return None,
    })
}

/// `<path d="M1 3 L9 3 L5 8 Z" fill="currentColor" />` on a 10 grid, drawn 11px.
fn disclosure_triangle(scale: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |bounds, _, window, _| {
            let unit = bounds.size.width.as_f32() / 10.0;
            let p = |x: f32, y: f32| {
                point(
                    bounds.origin.x + px(x * unit),
                    bounds.origin.y + px(y * unit),
                )
            };
            let mut path = PathBuilder::fill();
            path.move_to(p(1.0, 3.0));
            path.line_to(p(9.0, 3.0));
            path.line_to(p(5.0, 8.0));
            path.close();
            if let Ok(path) = path.build() {
                let color = window.text_style().color;
                window.paint_path(path, color);
            }
        },
    )
    .size(px(11.0 * scale))
}
