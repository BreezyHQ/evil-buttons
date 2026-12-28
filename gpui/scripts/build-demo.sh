#!/usr/bin/env bash
# Builds the GPUI demo gallery to wasm, to try the buttons in a browser. The site
# doesn't use it. Writes gpui/target/demo by default: serve that folder and open
# index.html?demo=hold-button.
# Requires: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.129
# Optional: wasm-opt (binaryen) shrinks the bundle further when it's on PATH.
set -euo pipefail
GPUI="$(cd "$(dirname "$0")/.." && pwd)"
TARGET="${CARGO_TARGET_DIR:-$GPUI/target}"
OUT="${1:-$TARGET/demo}"

cd "$GPUI"
cargo build --release --target wasm32-unknown-unknown -p evilbuttons-gallery
mkdir -p "$OUT"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" --out-name gallery \
  "$TARGET/wasm32-unknown-unknown/release/gallery.wasm"
if wasm-opt --version >/dev/null 2>&1; then
  wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-reference-types \
    "$OUT/gallery_bg.wasm" -o "$OUT/gallery_bg.wasm"
fi
cp crates/gallery/index.html "$OUT/index.html"
ls -lh "$OUT"
