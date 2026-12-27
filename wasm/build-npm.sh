#!/usr/bin/env bash
# Builds the wasm module and copies it into the npm package folder wasm/js.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown -p ricemath-sht-wasm
cp target/wasm32-unknown-unknown/release/ricemath_sht_wasm.wasm wasm/js/ricemath_sht.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
