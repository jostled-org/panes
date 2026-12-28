#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
tree=(cargo tree --locked --prefix none --format '{p}')
# Check normal, build and dev dependencies across every platform. Even a direct
# paste dependency in panes-leptos must fail the second check.
outside=$("${tree[@]}" --all-features --target all --workspace --exclude panes-leptos)
pruned=$("${tree[@]}" --all-features --target all -p panes-leptos --prune leptos)
for crate in leptos paste; do
  if [[ $'\n'"$outside"$'\n'"$pruned" == *$'\n'"$crate "* ]]; then
    printf '%s is only allowed through the Leptos dependency in panes-leptos\n' "$crate" >&2
    exit 1
  fi
done
for features in '' widgets charts widgets,charts; do
  graph=$("${tree[@]}" --target wasm32-unknown-unknown -p panes-leptos --no-default-features --features "$features" -e normal,build)
  banned=(femtovg wgpu egui ratatui)
  [[ $features == *widgets* ]] || banned+=(panes-widgets)
  [[ $features == *charts* ]] || banned+=(panes-charts)
  for crate in "${banned[@]}"; do
    if [[ $'\n'"$graph" == *$'\n'"$crate "* ]]; then
      printf '%s reached the browser adapter with features [%s]\n' "$crate" "$features" >&2
      exit 1
    fi
  done
done
