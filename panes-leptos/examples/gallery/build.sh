#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../../.."
sets=(layout widgets charts both)
if [[ $# -gt 0 ]]; then sets=("$@"); fi
for set in "${sets[@]}"; do
  case "$set" in
    layout) features=(--features "") ;;
    widgets|charts) features=(--features "$set") ;;
    both) features=(--features "widgets,charts") ;;
    *) exit 2 ;;
  esac
  site="target/leptos-web/$set"
  cargo build --locked -p panes-leptos --target wasm32-unknown-unknown --example leptos_gallery --release --no-default-features "${features[@]}"
  "${WASM_BINDGEN:-wasm-bindgen}" --target web --out-dir "$site" target/wasm32-unknown-unknown/release/examples/leptos_gallery.wasm
  cp panes-leptos/examples/gallery/index.html "$site/"
  printf '%s compressed bytes ' "$set"
  gzip -cn -9 "$site/leptos_gallery_bg.wasm" | wc -c
done
