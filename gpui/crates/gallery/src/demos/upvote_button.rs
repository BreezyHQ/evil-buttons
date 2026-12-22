use evilbuttons::{UpvoteButton, Vote};
use gpui::{AnyElement, IntoElement};

use super::{Demo, Theme, id, prop_f32};

pub const DEMO: Demo = Demo {
    slug: "upvote-button",
    variants: &["default", "already-downvoted"],
    render,
};

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let button = UpvoteButton::new(id("upvote-button", variant));
    let button = match variant {
        "default" => button.score(665),
        "already-downvoted" => button.score(13).default_vote(Vote::Down),
        "live" => button.score(prop_f32("score", 665.0).round() as i64),
        _ => return None,
    };
    Some(button.into_any_element())
}
