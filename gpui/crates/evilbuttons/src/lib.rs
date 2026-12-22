//! # Evil Buttons for GPUI
//!
//! Playful, highly animated, slightly evil buttons for [GPUI](https://gpui.rs),
//! ported from the [Evil Buttons](https://www.evilbuttons.com) React registry.
//! Live demos run in the browser at <https://gpui.evilbuttons.com>.
//!
//! Every button is a stateless builder (`RenderOnce`) that keeps its animation
//! state in GPUI's keyed element state, so you can drop one into any `render`:
//!
//! ```ignore
//! use evilbuttons::{HoldButton, MinimalButton};
//!
//! div()
//!     .child(MinimalButton::new("continue", "Continue").on_click(|_, _, _| {}))
//!     .child(HoldButton::new("delete").on_confirm(|_, _| delete_account()))
//! ```
//!
//! Give each button an id that is unique among its siblings; its animation
//! state is keyed by it.
//!
//! Most buttons stand out from the page: dark on a light one, light on a dark
//! one. They follow the window's appearance; if your app has its own theme, set
//! the [`PageTheme`] global, or pin one button's face with its `tone` setter.

// Shared building blocks.
mod icons;
mod interaction;
mod letters;
pub mod motion;
mod picture;
mod social;
mod surface;

pub use interaction::ClickHandler;
pub use surface::{PRESS_SCALE, PageTheme, Tone};

// One module per button; each re-exports its public types at the crate root.
mod add_to_cart;
pub use add_to_cart::*;
mod aqua;
pub use aqua::*;
mod ash_burst;
pub use ash_burst::*;
mod black_hole;
pub use black_hole::*;
mod brutal;
pub use brutal::*;
mod chrome;
pub use chrome::*;
mod clap;
pub use clap::*;
mod click_powerup;
pub use click_powerup::*;
mod command;
pub use command::*;
mod confetti;
pub use confetti::*;
mod cookie;
pub use cookie::*;
mod cooldown;
pub use cooldown::*;
mod copy;
pub use copy::*;
mod demonic;
pub use demonic::*;
mod dither;
pub use dither::*;
mod doubt;
pub use doubt::*;
mod evil_eye;
pub use evil_eye::*;
mod flip_dot;
pub use flip_dot::*;
mod frame;
pub use frame::*;
mod get;
pub use get::*;
mod glitch;
pub use glitch::*;
mod heart;
pub use heart::*;
mod highlight;
pub use highlight::*;
mod hold;
pub use hold::*;
mod holo;
pub use holo::*;
mod like;
pub use like::*;
mod mimic;
pub use mimic::*;
mod minecraft;
pub use minecraft::*;
mod minimal;
pub use minimal::*;
mod morph_status;
pub use morph_status::*;
mod movie_pass;
pub use movie_pass::*;
mod neon;
pub use neon::*;
mod possessed;
pub use possessed::*;
mod ransom;
pub use ransom::*;
mod realistic_switch;
pub use realistic_switch::*;
mod retro;
pub use retro::*;
mod reveal;
pub use reveal::*;
mod send;
pub use send::*;
mod shiny;
pub use shiny::*;
mod skip_ad;
pub use skip_ad::*;
mod slide_to_detonate;
pub use slide_to_detonate::*;
mod slime;
pub use slime::*;
mod star_thief;
pub use star_thief::*;
mod sticky;
pub use sticky::*;
mod stretchy;
pub use stretchy::*;
mod subscribe;
pub use subscribe::*;
mod tamper_seal;
pub use tamper_seal::*;
mod three_d;
pub use three_d::*;
mod thruster;
pub use thruster::*;
mod troll;
pub use troll::*;
mod upvote;
pub use upvote::*;
mod voodoo;
pub use voodoo::*;
