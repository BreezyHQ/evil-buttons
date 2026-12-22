# Evil Buttons for GPUI

Playful, highly animated, slightly evil buttons for [GPUI](https://gpui.rs), Zed's Rust UI
framework. They're ported from the [Evil Buttons](https://www.evilbuttons.com) React registry,
which lives at the root of this repo.

**Live demos: [evilbuttons.com/docs/gpui](https://www.evilbuttons.com/docs/gpui).** Every preview there is the
real Rust component, compiled to WebAssembly and rendered by GPUI's browser platform.

```sh
cargo add evilbuttons
# or track this repo directly
cargo add evilbuttons --git https://github.com/radiumcoders/Evil-Buttons
```

```rust
use evilbuttons::{HoldButton, MinimalButton};

div()
    .child(MinimalButton::new("continue", "Continue").on_click(|_, _, _| {}))
    .child(HoldButton::new("delete").on_confirm(|_, _| delete_account()))
```

Most buttons are dark on a light page and light on a dark one. They follow the window's appearance.
If your app has its own theme, set the `PageTheme` global when it changes:

```rust
cx.set_global(evilbuttons::PageTheme::Dark);
```

To keep one button's face the same everywhere, pass it `.tone(Tone::Dark)` or `.tone(Tone::Light)`.

51 Evil Buttons are ported: 3DButton (`ThreeDButton`), AddToCartButton, AquaButton,
AshBurstButton, BlackHoleButton, BrutalButton, ChromeButton, ClapButton, ClickPowerUp,
CommandButton, ConfettiButton, CookieButton, CooldownButton, CopyButton, DemonicButton,
DitherButton, DoubtButton, EvilEyeButton, FlipDotButton, FrameButton, GetButton,
GlitchButton, HeartButton, HighlightButton, HoldButton, HoloButton, LikeButton,
MimicButton, MinecraftButton, MinimalButton, MorphStatusButton, MoviePassButton,
NeonButton, PossessedButton, RansomButton, RealisticSwitch, RetroButton, RevealButton,
SendButton, ShinyButton, SkipAdButton, SlideToDetonate, SlimeButton, StarThiefButton,
StickyButton, SubscribeButton, TamperSealButton, ThrusterButton, TrollButton, UpvoteButton
and VoodooButton. The crate also ships StretchyButton, which has no React version.
The WebGL, canvas and physics effects of the originals are re-created natively with
GPUI paint primitives.

The crate targets `gpui-pre` 0.3 (the published snapshot of Zed's GPUI, which includes the web
platform). Each button is a `RenderOnce` builder that keeps its animation state in GPUI's keyed
element state, so give each one an id that's unique among its siblings.

## Layout

```
gpui/Cargo.toml             Cargo workspace
gpui/crates/evilbuttons     the published crate (one module per button in src/)
gpui/crates/gallery         the demos the docs pages embed, compiled to WebAssembly
gpui/scripts/build-demo.sh  builds the gallery into public/demo/ (`pnpm demo:build`)
gpui/rust-toolchain.toml    current stable Rust + the wasm32 target
```

CI for this folder is `.github/workflows/gpui.yml` (fmt, clippy, tests and a wasm32 build). It only
runs when something under `gpui/` changes, and the evilbuttons.com Vercel build skips commits that
only touch `gpui/`.

## Develop

```sh
cd gpui
cargo test -p evilbuttons
cargo clippy -p evilbuttons -- -D warnings
cargo build --release --target wasm32-unknown-unknown -p evilbuttons
```

The demo gallery and the docs pages live in this repo too. To see your changes in the docs, run
`pnpm demo:build` from the repo root (it needs `wasm-bindgen-cli` 0.2.129), then `pnpm dev` and
open `/docs/gpui/<slug>`.

## Adding a button

Every new button needs a GPUI version, so port it in the same change as the React one.

1. Port it to `gpui/crates/evilbuttons/src/<name>.rs` and export it from `lib.rs`.
2. Add its demo to `gpui/crates/gallery/src/demos/<name>.rs` and register it in `demos/mod.rs`
   (`mod` and `ALL`).
3. Add its docs page, `content/docs/gpui/<slug>.mdx`.
4. Add its Props panel config to `components/gpui-dials.ts`, with the React prop names.
5. Add it to the list at the top of this file.

## License

Apache-2.0
