use evilbuttons::{MoviePassButton, MoviePassVariant};
use gpui::{AnyElement, IntoElement};

use super::{Demo, MONO, Theme, id, prop_bool, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "movie-pass",
    // `tilt` and `snap` double as the landing carousel variants.
    variants: &["default", "tilt", "snap", "keep-it-torn"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("movie-pass", variant);
    let button = match variant {
        "default" => MoviePassButton::new(id, "Admit One"),
        "tilt" => MoviePassButton::new(id, "Book Seat").variant(MoviePassVariant::Tilt),
        "snap" => MoviePassButton::new(id, "Book Seat").variant(MoviePassVariant::Snap),
        "keep-it-torn" => MoviePassButton::new(id, "Backstage")
            .variant(MoviePassVariant::Tilt)
            .reset_delay(None)
            .stub("VIP"),
        "live" => {
            let variant = match prop_str("variant", "tilt").as_ref() {
                "snap" => MoviePassVariant::Snap,
                _ => MoviePassVariant::Tilt,
            };
            let stub = prop_str("stub", "");
            let button = MoviePassButton::new(id, prop_str("label", "Admit One"))
                .variant(variant)
                .reset_delay(prop_bool("autoReset", true).then(|| prop_ms("resetDelay", 1800)));
            if stub.trim().is_empty() {
                button
            } else {
                button.stub(stub)
            }
        }
        _ => return None,
    };
    Some(button.stub_font(MONO).into_any_element())
}
