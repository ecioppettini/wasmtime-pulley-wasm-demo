#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! rustup target list --installed | grep -qx "wasm32-unknown-unknown"; then
  echo "Missing Rust target: wasm32-unknown-unknown"
  echo "Install it with: rustup target add wasm32-unknown-unknown"
  exit 1
fi

cargo build -p sample-guest --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/sample_guest.wasm web/sample_guest.wasm

cargo run -p precompile-guest --release -- \
  web/sample_guest.wasm \
  web/sample_guest.cwasm

wasm-pack build crates/precompile-guest \
  --target web \
  --release \
  --out-dir ../../web/precompile-pkg
perl -0pi -e 's/from "env"/from "..\/env.js"/g' web/precompile-pkg/precompile_guest.js

wasm-pack build crates/browser-host \
  --target web \
  --release \
  --out-dir ../../web/pkg
