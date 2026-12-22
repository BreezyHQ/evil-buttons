//! Demo host for the GPUI live previews in the docs (evilbuttons.com/docs/gpui).
//!
//! In the browser each docs preview is an iframe running this binary with
//! `?demo=<slug>&variant=<name>&theme=<dark|light>`; it renders that one demo
//! centred on the page. Natively, `cargo run -p evilbuttons-gallery` shows
//! every demo in one window (pass `--theme light` for the light background).

#![cfg_attr(target_family = "wasm", no_main)]

mod demos;

use demos::{SANS, Theme};
use futures::StreamExt;
use gpui::{
    App, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, size,
};
use gpui::{FocusHandle, KeyBinding, actions};
use std::collections::HashMap;

actions!(gallery, [FocusNext, FocusPrev]);

mod fonts {
    include!(concat!(env!("OUT_DIR"), "/fonts.rs"));
}

struct Gallery {
    /// `None` shows every demo; a slug alone shows all of its variants.
    slug: Option<String>,
    variant: Option<String>,
    theme: Theme,
    /// Set once the docs Props panel has sent values: render the `"live"` variant.
    live: bool,
    /// Focused at startup so Tab reaches the root's actions before any button has focus.
    focus: FocusHandle,
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme;
        let root = div()
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.background())
            .text_color(theme.foreground())
            .font_family(SANS)
            // Tab / Shift-Tab move between buttons (every button is a tab stop).
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrev, window, cx| window.focus_prev(cx));

        if let (Some(slug), Some(variant)) = (&self.slug, &self.variant) {
            let demo = demos::find(slug).and_then(|demo| {
                self.live
                    .then(|| (demo.render)("live", theme))
                    .flatten()
                    .or_else(|| (demo.render)(variant, theme))
            });
            return root.child(demo.unwrap_or_else(|| {
                div()
                    .child(format!("Unknown demo: {slug}/{variant}"))
                    .into_any_element()
            }));
        }
        let shown = demos::ALL
            .iter()
            .filter(|demo| self.slug.as_deref().is_none_or(|slug| slug == demo.slug))
            .flat_map(|demo| {
                demo.variants
                    .iter()
                    .filter_map(move |v| (demo.render)(v, theme))
            });
        root.child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(56.0))
                .p(px(56.0))
                .items_center()
                .justify_center()
                .children(shown),
        )
    }
}

fn load_fonts(cx: &App) {
    let fonts = fonts::FONTS
        .iter()
        .map(|bytes| std::borrow::Cow::Borrowed(*bytes))
        .collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        log::error!("failed to load fonts: {error:#}");
    }
}

type PropsReceiver = futures::channel::mpsc::UnboundedReceiver<HashMap<String, demos::PropValue>>;

fn run(
    app: gpui::Application,
    slug: Option<String>,
    variant: Option<String>,
    theme: Theme,
    props: Option<PropsReceiver>,
) {
    app.run(move |cx: &mut App| {
        load_fonts(cx);
        // The page follows `?theme=` (or `--theme`), not the system.
        cx.set_global(theme.page());
        cx.bind_keys([
            KeyBinding::new("tab", FocusNext, None),
            KeyBinding::new("shift-tab", FocusPrev, None),
        ]);
        let window_size = if variant.is_some() {
            size(px(480.), px(320.))
        } else {
            size(px(1100.), px(560.))
        };
        let bounds = Bounds::centered(None, window_size, cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| {
                    if let Some(mut props) = props {
                        cx.spawn(async move |this, cx| {
                            while let Some(values) = props.next().await {
                                demos::set_live_props(values);
                                if this
                                    .update(cx, |gallery: &mut Gallery, cx| {
                                        gallery.live = true;
                                        cx.notify();
                                    })
                                    .is_err()
                                {
                                    break;
                                }
                            }
                        })
                        .detach();
                    }
                    Gallery {
                        slug,
                        variant,
                        theme,
                        live: false,
                        focus: cx.focus_handle(),
                    }
                });
                window.focus(&view.read(cx).focus.clone(), cx);
                view
            },
        )
        .expect("failed to open window");
        cx.activate(true);
    });
}

#[cfg(not(target_family = "wasm"))]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let theme = Theme::parse(flag("--theme").as_deref().unwrap_or("dark"));
    // `--demo <slug>` shows all of its variants; add `--variant <name>` for one.
    run(
        gpui_platform::application(),
        flag("--demo"),
        flag("--variant"),
        theme,
        None,
    );
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    gpui_web::init_logging();

    let params = web_sys::window()
        .and_then(|w| w.location().search().ok())
        .and_then(|search| web_sys::UrlSearchParams::new_with_str(&search).ok());
    let get = |key: &str| params.as_ref().and_then(|p| p.get(key));
    let theme = Theme::parse(get("theme").as_deref().unwrap_or("dark"));
    let slug = get("demo").unwrap_or_else(|| "minimal-button".into());
    let variant = get("variant").unwrap_or_else(|| "default".into());

    let props = listen_for_props();

    // Single-threaded: no SharedArrayBuffer / COOP+COEP headers needed.
    let platform = std::rc::Rc::new(gpui_web::WebPlatform::new(false));
    run(
        gpui::Application::with_platform(platform),
        Some(slug),
        Some(variant),
        theme,
        Some(props),
    );
}

/// Receives `{ type: "evil-buttons-gpui:props", props: {...} }` from the docs page.
#[cfg(target_family = "wasm")]
fn listen_for_props() -> PropsReceiver {
    use wasm_bindgen::{JsCast, closure::Closure};

    let (tx, rx) = futures::channel::mpsc::unbounded();
    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            let data = event.data();
            let kind = js_sys::Reflect::get(&data, &"type".into())
                .ok()
                .and_then(|v| v.as_string());
            if kind.as_deref() != Some("evil-buttons-gpui:props") {
                return;
            }
            let Ok(props) = js_sys::Reflect::get(&data, &"props".into()) else {
                return;
            };
            let Some(object) = props.dyn_ref::<js_sys::Object>() else {
                return;
            };
            let mut values = HashMap::new();
            for entry in js_sys::Object::entries(object).iter() {
                let pair = js_sys::Array::from(&entry);
                let Some(key) = pair.get(0).as_string() else {
                    continue;
                };
                let value = pair.get(1);
                let value = if let Some(b) = value.as_bool() {
                    demos::PropValue::Bool(b)
                } else if let Some(n) = value.as_f64() {
                    demos::PropValue::Num(n)
                } else if let Some(s) = value.as_string() {
                    demos::PropValue::Str(s)
                } else {
                    continue;
                };
                values.insert(key, value);
            }
            tx.unbounded_send(values).ok();
        });
    if let Some(window) = web_sys::window() {
        window
            .add_event_listener_with_callback("message", on_message.as_ref().unchecked_ref())
            .ok();
    }
    on_message.forget();
    rx
}
