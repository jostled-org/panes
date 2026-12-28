[![crates.io](https://img.shields.io/crates/v/panes.svg)](https://crates.io/crates/panes)
[![docs.rs](https://docs.rs/panes/badge.svg)](https://docs.rs/panes)
[![CI](https://github.com/jostled-org/panes/actions/workflows/ci.yml/badge.svg)](https://github.com/jostled-org/panes/actions)
[![downloads](https://img.shields.io/crates/d/panes.svg)](https://crates.io/crates/panes)
[![dependencies](https://deps.rs/repo/github/jostled-org/panes/status.svg)](https://deps.rs/repo/github/jostled-org/panes)
[![license](https://img.shields.io/crates/l/panes.svg)](https://github.com/jostled-org/panes/blob/main/LICENSE-MIT)

You keep rebuilding the same pane manager in every app: split views, stacks, dashboards, resize handles, focus order, and panel insertion rules.

**panes** is a pane layout and runtime engine. It computes panel rectangles without rendering them, so the same layout logic can power ratatui, egui, the browser, canvas, wasm, or your own renderer.

Describe panels in rows, columns, grids, and tiling presets. panes solves the geometry via Taffy, tracks runtime state like focus and mutations, and hands back a map of `PanelId -> Rect`. The core has no widget or renderer dependencies.

Use it when you need more than static flexbox: split-pane apps, IDE-like shells, dashboards, game HUDs, TUI workspaces, or any UI where panels are added, removed, resized, focused, or restored from snapshots.

## Proof

```rust
use panes::{layout, grow, fixed};

// Game HUD: health bar pinned at 40px, viewport fills the rest
let layout = layout! {
    col {
        row {
            panel("viewport", grow: 1.0)
        }
        row(gap: 4.0) {
            panel("health", fixed: 40.0)
            panel("inventory", grow: 1.0)
            panel("minimap", fixed: 48.0)
        }
    }
}?;

let resolved = layout.resolve(800.0, 600.0)?;
for entry in resolved.panels() {
    println!("{}: {:?}", entry.kind, entry.rect);
}
```

## Install

```
cargo add panes
```

Optional features:

| Feature | What it enables |
|---------|----------------|
| `serde` | `Serialize`/`Deserialize` on `Rect`, `PanelId`, `NodeId` |
| `toml`  | Load layouts from TOML strings/files (implies `serde`) |

## Usage

Build custom layouts or pick from 13 presets. Pass any coordinate system: pixels, logical points, terminal cells.

```rust
// Custom — full control with the layout macro
let layout = layout! {
    row(gap: 8.0) {
        panel("editor", grow: 2.0)
        col {
            panel("chat")
            panel("status", fixed: 3.0)
        }
    }
}?;
```

```rust
// Grid — responsive card layout with column and row spans
let layout = layout! {
    grid(auto_fit: 200.0, gap: 12.0) {
        panel("metric-a")
        panel("metric-b")
        panel("detail", span: 2)
        panel("chart", rows: 2)
        panel("banner", full_width: true)
    }
}?;
```

```rust
// Preset — one-liner for common patterns
Layout::master_stack(["editor", "chat", "status"]).master_ratio(0.6).gap(1.0)
```

```rust
// Runtime — add/remove panels, focus navigation, frame diffing
let mut rt = Layout::master_stack(["editor", "chat", "status"])
    .master_ratio(0.6).gap(1.0).into_runtime()?;

rt.add_panel("terminal".into())?;          // insert after focused, rebuild via strategy
rt.add_panel_with("logs".into(), Placement::End)?;  // append to end
rt.swap_next()?;                           // reorder in sequence
rt.focus_next();
let (target, outcome) = rt.focus_direction_current(FocusDirection::Right)?;

let frame = rt.resolve(80.0, 24.0)?;
let diff = rt.last_diff();  // added, removed, moved, resized, unchanged

// Snapshot — save session state, restore later
let snapshot = rt.snapshot()?;
// serde_json::to_string(&snapshot)?;  // with `serde` feature
let mut rt2 = LayoutRuntime::from_snapshot(snapshot)?;
```

Choose an adapter for your renderer.

| Crate | Target | Rect type |
|---|---|---|
| [`panes-ratatui`](https://crates.io/crates/panes-ratatui) | ratatui | `ratatui::layout::Rect` (u16, edge-rounded) |
| [`panes-egui`](https://crates.io/crates/panes-egui) | egui | `egui::Rect` (f32) |
| [`panes-femtovg`](https://github.com/jostled-org/panes/tree/main/panes-femtovg) | FemtoVG | `&panes::Rect` with local coordinates and scoped clipping |
| [`panes-css`](https://crates.io/crates/panes-css) | Browser | CSS declarations (browser solves layout) |
| [`panes-wasm`](https://crates.io/crates/panes-wasm) | Canvas/JS | `WasmRect` (f64) |

[`panes-widgets`](https://github.com/jostled-org/panes/tree/main/panes-widgets) renders the same 39 control definitions through FemtoVG, Ratatui, egui, CSS or WASM. Select the integrations with Cargo features. The web integrations share accessible HTML and use either CSS layout or positions resolved in Rust. Disable default features to use widgets without FemtoVG.

[`panes-charts`](panes-charts/README.md) resolves ten chart and time-navigation components for the same five exporters. It supports linked inspection, thresholds, live updates and bounded history. Use the headless API on its own or combine charts and widgets in one layout.

[`panes-leptos`](panes-leptos/README.md) provides reactive layouts for Leptos CSR. Enable `widgets` for all 39 controls and `charts` for SVG and Canvas 2D plots. The gallery shows how to connect them with Rust signals and typed callbacks.

See the [demo app](https://github.com/jostled-org/p3-demo) for a working ratatui example, or try the [live wasm demo](https://jostled-org.github.io/p3-demo/wasm/).

For ratatui, `panes_ratatui::resolve()` handles the f32→u16 terminal cell conversion automatically — no manual quantization:

```rust
terminal.draw(|frame| {
    let panes = panes_ratatui::resolve(&mut rt, frame.area())?;
    for entry in panes.panels() {
        frame.render_widget(make_widget(entry.kind), entry.rect);
    }
    for (entry, is_focused) in panes.focused_panels(rt.focused()) {
        let style = if is_focused { highlight } else { normal };
        frame.render_widget(styled_block(entry.kind, style), entry.rect);
    }
})?;
```

For other adapters, `panels()` yields `PanelEntry { id, kind, rect, kind_index }` with native rect types — no hashmap, no cross-referencing.

## Performance

`LayoutRuntime` resolves a 100-panel flat layout in <1µs on the hot path — roughly 3x over raw Taffy. The abstraction layer (tree compilation, rect resolution, frame diffing) adds minimal overhead.

See [`benches/`](benches/) for methodology.

## Documentation

See the [User Guide](docs/GUIDE.md) for the full API: all 13 presets, the layout macro, TOML configuration, runtime mutations, frame diffing, animation, and render adapters.

## License

MIT or Apache 2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
