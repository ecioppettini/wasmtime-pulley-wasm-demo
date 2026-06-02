#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! rustup target list --installed | grep -qx "wasm32-unknown-unknown"; then
  echo "Missing Rust target: wasm32-unknown-unknown"
  echo "Install it with: rustup target add wasm32-unknown-unknown"
  exit 1
fi

wasm-pack build crates/browser-host \
  --target web \
  --release \
  --out-dir ../../web/pkg
perl -0pi -e 's/from "env"/from "..\/env.js"/g' web/pkg/browser_host.js
