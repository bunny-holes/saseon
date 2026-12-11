#!/usr/bin/env bash
# Builds the gallery for the browser into target/web: the wasm module, its JavaScript and the page that runs it.
# Needs the wasm32-unknown-unknown target and wasm-bindgen-cli of the version in Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo rustc --locked -p saseon-gallery --lib --target wasm32-unknown-unknown --release --crate-type cdylib
out=target/web
rm -rf "$out"
wasm-bindgen --target web --no-typescript --out-dir "$out" target/wasm32-unknown-unknown/release/saseon_gallery.wasm
cp gallery/web/index.html "$out/"
