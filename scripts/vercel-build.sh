#!/usr/bin/env bash
# Vercel build for evilbuttons.com. Installs a Rust toolchain + prebuilt
# wasm-bindgen, builds the GPUI demo bundle the /docs/gpui previews load into
# public/demo, then builds the site.
set -euo pipefail
WASM_BINDGEN_VERSION=0.2.129
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

# Vercel's image ships an older Rust that can't build GPUI, so always use our
# own rustup in $HOME; it installs the toolchain from gpui/rust-toolchain.toml.
export CARGO_HOME="$HOME/.cargo" RUSTUP_HOME="$HOME/.rustup"
if [ ! -x "$CARGO_HOME/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain none --no-modify-path
fi
export PATH="$CARGO_HOME/bin:$PATH"
# Install stable outright and make it the default: newer rustup no longer
# installs the toolchain named in gpui/rust-toolchain.toml on its own.
rustup toolchain install stable --profile minimal \
  --target wasm32-unknown-unknown --component rustfmt,clippy
rustup default stable
cd "$ROOT/gpui"
rustc --version

if ! wasm-bindgen --version 2>/dev/null | grep -q "$WASM_BINDGEN_VERSION"; then
  mkdir -p "$HOME/.local/bin"
  curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${WASM_BINDGEN_VERSION}/wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl.tar.gz" \
    | tar -xz -C "$HOME/.local/bin" --strip-components=1 "wasm-bindgen-${WASM_BINDGEN_VERSION}-x86_64-unknown-linux-musl/wasm-bindgen"
  export PATH="$HOME/.local/bin:$PATH"
fi

# Vercel keeps node_modules between deploys, so compiled crates live there and
# deploys that don't touch gpui/ only relink. pnpm install leaves dot folders alone.
export CARGO_TARGET_DIR="$ROOT/node_modules/.cache/gpui-target"
bash "$ROOT/gpui/scripts/build-demo.sh" "$ROOT/public/demo"

cd "$ROOT"
pnpm build
