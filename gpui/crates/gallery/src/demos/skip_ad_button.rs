use evilbuttons::SkipAdButton;
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_f32, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "skip-ad-button",
    variants: &["default", "merciful", "cruel"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("skip-ad-button", variant);
    let button = match variant {
        "default" => SkipAdButton::new(id).reset_after(Duration::from_millis(2000)),
        "merciful" => SkipAdButton::new(id)
            .seconds(3)
            .ads(1)
            .reset_after(Duration::from_millis(2000)),
        "cruel" => SkipAdButton::new(id)
            .seconds(2)
            .ads(5)
            .more_label("Just one more")
            .reset_after(Duration::from_millis(2000)),
        "live" => {
            let whole = |key, default| prop_f32(key, default).max(1.0).round() as u32;
            let (seconds, ads) = (whole("seconds", 5.0), whole("ads", 2.0));
            // A new countdown needs a new button, so both are part of the id.
            SkipAdButton::new(format!("{id}/{seconds}/{ads}"))
                .seconds(seconds)
                .ads(ads)
                .more_label(prop_str("moreLabel", "One more ad"))
                .reset_after(prop_ms("resetAfter", 2000))
        }
        _ => return None,
    };
    Some(button.into_any_element())
}
