use evilbuttons::{MorphStatusButton, MorphStatusButtonStatus};
use gpui::{AnyElement, IntoElement};
use std::time::Duration;

use super::{Demo, Theme, id, prop_ms, prop_str};

pub const DEMO: Demo = Demo {
    slug: "morph-status-button",
    variants: &["default", "fail"],
    render,
};

/// A fake 1.2s async action, like the React demo's `setTimeout` promise.
const WORK: Duration = Duration::from_millis(1200);

fn render(variant: &str, _theme: Theme) -> Option<AnyElement> {
    let id = id("morph-status-button", variant);
    Some(match variant {
        "default" => MorphStatusButton::new(id)
            .label("Save changes")
            .on_click_async(|_, _, cx| {
                let work = cx.background_executor().timer(WORK);
                async move {
                    work.await;
                    Ok::<(), ()>(())
                }
            })
            .into_any_element(),
        "fail" => MorphStatusButton::new(id)
            .label("Deploy")
            .on_click_async(|_, _, cx| {
                let work = cx.background_executor().timer(WORK);
                async move {
                    work.await;
                    Err::<(), ()>(())
                }
            })
            .into_any_element(),
        "live" => {
            let button = MorphStatusButton::new(id)
                .label(prop_str("label", "Save changes"))
                .loading_label(prop_str("loadingLabel", "Working…"))
                .success_label(prop_str("successLabel", "Done"))
                .error_label(prop_str("errorLabel", "It broke. Your fault."))
                .reset_after(prop_ms("resetAfter", 1800))
                .on_click_async(|_, _, cx| {
                    let work = cx.background_executor().timer(WORK);
                    async move {
                        work.await;
                        Ok::<(), ()>(())
                    }
                });
            let status = match prop_str("status", "auto").as_ref() {
                "idle" => Some(MorphStatusButtonStatus::Idle),
                "loading" => Some(MorphStatusButtonStatus::Loading),
                "success" => Some(MorphStatusButtonStatus::Success),
                "error" => Some(MorphStatusButtonStatus::Error),
                _ => None,
            };
            match status {
                Some(status) => button.status(status).into_any_element(),
                None => button.into_any_element(),
            }
        }
        _ => return None,
    })
}
