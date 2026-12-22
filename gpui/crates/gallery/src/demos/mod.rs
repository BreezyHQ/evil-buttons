//! One file per button. Each exposes a `DEMO` describing its variants; the
//! variant names are the `?variant=` values the docs site embeds.

use evilbuttons::PageTheme;
use gpui::{Hsla, Rgba, SharedString, rgb};
use std::{cell::RefCell, collections::HashMap, time::Duration};

mod add_to_cart_button;
mod aqua_button;
mod ash_burst_button;
mod black_hole_button;
mod brutal_button;
mod chrome_button;
mod clap_button;
mod click_power_up;
mod command_button;
mod confetti_button;
mod cookie_button;
mod cooldown_button;
mod copy_button;
mod demonic_button;
mod dither_button;
mod doubt_button;
mod evil_eye_button;
mod flip_dot_button;
mod frame_button;
mod get_button;
mod glitch_button;
mod heart_button;
mod highlight_button;
mod hold_button;
mod holo_button;
mod like_button;
mod mimic_button;
mod minecraft_button;
mod minimal_button;
mod morph_status_button;
mod movie_pass;
mod neon_button;
mod possessed_button;
mod ransom_button;
mod realistic_switch;
mod retro_button;
mod reveal_button;
mod send_button;
mod shiny_button;
mod skip_ad_button;
mod slide_to_detonate;
mod slime_button;
mod star_thief_button;
mod sticky_button;
mod subscribe_button;
mod tamper_seal_button;
mod three_d_button;
mod thruster_button;
mod troll_button;
mod upvote_button;
mod voodoo_button;

/// Sans and mono families bundled with the gallery (see `assets/fonts`).
pub const SANS: &str = "Geist";
pub const MONO: &str = "Geist Mono";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn parse(value: &str) -> Self {
        if value == "light" {
            Self::Light
        } else {
            Self::Dark
        }
    }
    pub fn is_dark(self) -> bool {
        self == Self::Dark
    }
    /// What the buttons are told about the page.
    pub fn page(self) -> PageTheme {
        match self {
            Self::Dark => PageTheme::Dark,
            Self::Light => PageTheme::Light,
        }
    }
    /// The docs page background (`--background`).
    pub fn background(self) -> Hsla {
        match self {
            Self::Dark => rgb(0x0a0a0a).into(),
            Self::Light => rgb(0xffffff).into(),
        }
    }
    /// The docs page text colour (`--foreground`).
    pub fn foreground(self) -> Hsla {
        match self {
            Self::Dark => rgb(0xfafafa).into(),
            Self::Light => rgb(0x0a0a0a).into(),
        }
    }
}

pub struct Demo {
    /// The docs slug, e.g. `hold-button`.
    pub slug: &'static str,
    /// Variant names; the first is the hero preview and is usually `default`.
    pub variants: &'static [&'static str],
    pub render: fn(&str, Theme) -> Option<gpui::AnyElement>,
}

/// Element id for one demo instance.
pub fn id(slug: &str, variant: &str) -> SharedString {
    format!("{slug}/{variant}").into()
}

pub const ALL: &[Demo] = &[
    minimal_button::DEMO,
    brutal_button::DEMO,
    shiny_button::DEMO,
    hold_button::DEMO,
    copy_button::DEMO,
    three_d_button::DEMO,
    aqua_button::DEMO,
    ash_burst_button::DEMO,
    chrome_button::DEMO,
    click_power_up::DEMO,
    command_button::DEMO,
    confetti_button::DEMO,
    cooldown_button::DEMO,
    demonic_button::DEMO,
    dither_button::DEMO,
    doubt_button::DEMO,
    evil_eye_button::DEMO,
    frame_button::DEMO,
    glitch_button::DEMO,
    highlight_button::DEMO,
    minecraft_button::DEMO,
    morph_status_button::DEMO,
    movie_pass::DEMO,
    realistic_switch::DEMO,
    reveal_button::DEMO,
    slide_to_detonate::DEMO,
    star_thief_button::DEMO,
    sticky_button::DEMO,
    tamper_seal_button::DEMO,
    thruster_button::DEMO,
    troll_button::DEMO,
    like_button::DEMO,
    heart_button::DEMO,
    subscribe_button::DEMO,
    upvote_button::DEMO,
    add_to_cart_button::DEMO,
    get_button::DEMO,
    skip_ad_button::DEMO,
    send_button::DEMO,
    cookie_button::DEMO,
    clap_button::DEMO,
    mimic_button::DEMO,
    voodoo_button::DEMO,
    possessed_button::DEMO,
    black_hole_button::DEMO,
    neon_button::DEMO,
    ransom_button::DEMO,
    slime_button::DEMO,
    flip_dot_button::DEMO,
    holo_button::DEMO,
    retro_button::DEMO,
];

pub fn find(slug: &str) -> Option<&'static Demo> {
    ALL.iter().find(|demo| demo.slug == slug)
}

// ---------------------------------------------------------------------------
// Live props: the docs page's Props panel (DialKit) posts its values into the
// demo iframe. The gallery stores them here and renders the demo's `"live"`
// variant, which reads them with the getters below. Keys are the React prop
// names used by the DialKit config (`label`, `duration`, `showValue`, …).
// ---------------------------------------------------------------------------

// Only the wasm build receives props from the docs page.
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq)]
pub enum PropValue {
    Str(String),
    Num(f64),
    Bool(bool),
}

thread_local! {
    static LIVE: RefCell<HashMap<String, PropValue>> = RefCell::new(HashMap::new());
}

pub fn set_live_props(props: HashMap<String, PropValue>) {
    LIVE.with(|live| *live.borrow_mut() = props);
}

fn live_prop(key: &str) -> Option<PropValue> {
    LIVE.with(|live| live.borrow().get(key).cloned())
}

/// A string prop, e.g. a label. Whitespace runs collapse to one space, as HTML
/// would render them (DialKit text fields can contain newlines).
pub fn prop_str(key: &str, default: &str) -> SharedString {
    match live_prop(key) {
        Some(PropValue::Str(s)) => s.split_whitespace().collect::<Vec<_>>().join(" ").into(),
        Some(PropValue::Num(n)) => n.to_string().into(),
        _ => SharedString::from(default.to_string()),
    }
}

pub fn prop_f32(key: &str, default: f32) -> f32 {
    match live_prop(key) {
        Some(PropValue::Num(n)) => n as f32,
        Some(PropValue::Str(s)) => s.parse().unwrap_or(default),
        _ => default,
    }
}

pub fn prop_bool(key: &str, default: bool) -> bool {
    match live_prop(key) {
        Some(PropValue::Bool(b)) => b,
        _ => default,
    }
}

/// A millisecond prop (React `duration={1500}`) as a `Duration`.
pub fn prop_ms(key: &str, default_ms: u64) -> Duration {
    Duration::from_millis(prop_f32(key, default_ms as f32).max(0.0).round() as u64)
}

/// A `#rrggbb` colour prop.
pub fn prop_color(key: &str, default: Hsla) -> Hsla {
    match live_prop(key) {
        Some(PropValue::Str(s)) => parse_hex(&s).unwrap_or(default),
        _ => default,
    }
}

fn parse_hex(s: &str) -> Option<Hsla> {
    let hex = s.trim().strip_prefix('#')?;
    let value = u32::from_str_radix(hex, 16).ok()?;
    let rgba: Rgba = match hex.len() {
        6 => rgb(value),
        8 => gpui::rgba(value),
        3 => {
            let (r, g, b) = ((value >> 8) & 0xf, (value >> 4) & 0xf, value & 0xf);
            rgb((r * 17) << 16 | (g * 17) << 8 | (b * 17))
        }
        _ => return None,
    };
    Some(rgba.into())
}
