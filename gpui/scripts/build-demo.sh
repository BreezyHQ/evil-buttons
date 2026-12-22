#!/usr/bin/env bash
# Builds the GPUI demo gallery to wasm and writes the browser bundle the docs
# iframes load (public/demo/ at the repo root by default).
# Requires: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.129
# Optional: wasm-opt (binaryen) shrinks the bundle further when it's on PATH.
set -euo pipefail
GPUI="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$GPUI/../public/demo}"
TARGET="${CARGO_TARGET_DIR:-$GPUI/target}"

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
