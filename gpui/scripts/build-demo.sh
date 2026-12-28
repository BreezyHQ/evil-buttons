#!/usr/bin/env bash
# Builds the GPUI demo gallery to wasm and writes the browser bundle the docs
# iframes load (public/demo/ at the repo root by default).
# Requires: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.129
set -euo pipefail
GPUI="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$GPUI/../public/demo}"
TARGET="${CARGO_TARGET_DIR:-$GPUI/target}"
BINDGEN_OUT="$TARGET/demo-bindgen"

cd "$GPUI"
cargo build --release --target wasm32-unknown-unknown -p evilbuttons-gallery
# The name section is a fifth of the file and only labels stack traces. There's no
# wasm-opt step: once names are gone it shrinks the raw file but not the download.
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section \
  --out-dir "$BINDGEN_OUT" --out-name gallery \
  "$TARGET/wasm32-unknown-unknown/release/gallery.wasm"
node "$GPUI/scripts/hash-demo.mjs" "$BINDGEN_OUT" "$OUT"
