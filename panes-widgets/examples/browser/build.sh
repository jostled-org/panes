#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
site=target/widgets-web
cargo build --locked -p panes-widgets --no-default-features --features css,wasm --example browser --target wasm32-unknown-unknown
"${WASM_BINDGEN:-wasm-bindgen}" --target web --out-dir "$site" target/wasm32-unknown-unknown/debug/examples/browser.wasm
cp panes-widgets/examples/browser/{index.html,app.js,style.css} "$site/"
cp panes-widgets/src/widgets.js "$site/"
