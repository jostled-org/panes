#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
site=target/charts-web
cargo build --locked -p panes-charts --features css,wasm,widgets --example charts_web --target wasm32-unknown-unknown
"${WASM_BINDGEN:-wasm-bindgen}" --target web --out-dir "$site" target/wasm32-unknown-unknown/debug/examples/charts_web.wasm
cp panes-charts/examples/web/{index.html,app.js} panes-widgets/src/widgets.js "$site/"
cp panes-charts/examples/shared/{lexend.ttf,Lexend-OFL.txt} "$site/"
