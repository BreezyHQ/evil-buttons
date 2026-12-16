use evilbuttons::ThrusterButton;
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};

use super::{Demo, Theme, id, prop_f32, prop_str};

pub const DEMO: Demo = Demo {
    slug: "thruster-button",
    variants: &["default", "afterburner", "low-fuel"],
    render,
};

fn render(variant: &str, theme: Theme) -> Option<AnyElement> {
    let id = id("thruster-button", variant);
    let button = match variant {
        "default" => ThrusterButton::new(id, "Liftoff"),
        "afterburner" => ThrusterButton::new(id, "Full Burn").thrust(7000.0),
        "low-fuel" => ThrusterButton::new(id, "Running on Fumes")
            .thrust(900.0)
            .tilt(18.0),
        "live" => ThrusterButton::new(id, prop_str("label", "Liftoff"))
            .thrust(prop_f32("thrust", 3200.0))
            .tilt(prop_f32("tilt", 10.0)),
        _ => return None,
    };
    // The button treats its parent as the playground: fill the whole preview.
    Some(
        div()
            .size_full()
            .child(button.dark(theme.is_dark()))
            .into_any_element(),
    )
}
