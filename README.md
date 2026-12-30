# Panes

[![crates.io](https://img.shields.io/crates/v/panes.svg)](https://crates.io/crates/panes)
[![docs.rs](https://docs.rs/panes/badge.svg)](https://docs.rs/panes)
[![CI](https://github.com/jostled-org/panes/actions/workflows/ci.yml/badge.svg)](https://github.com/jostled-org/panes/actions)
[![downloads](https://img.shields.io/crates/d/panes.svg)](https://crates.io/crates/panes)
[![dependencies](https://deps.rs/repo/github/jostled-org/panes/status.svg)](https://deps.rs/repo/github/jostled-org/panes)
[![license](https://img.shields.io/crates/l/panes.svg)](https://github.com/jostled-org/panes/blob/main/LICENSE-MIT)

Panes is a Rust library for arranging panels in a window, terminal, or browser.
You describe the layout and give Panes the available width and height.
Panes calculates a rectangle for each panel. Your renderer draws the contents.

In this layout, the editor keeps 60% of the width.
When you open a terminal, the panels on the right share the space.

```text
Before                              After

┌─────────────────┬───────────┐     ┌─────────────────┬───────────┐
│                 │           │     │                 │ chat      │
│                 │ chat      │     │                 ├───────────┤
│ editor          ├───────────┤     │ editor          │ logs      │
│                 │ logs      │     │                 ├───────────┤
│                 │           │     │                 │ terminal  │
└─────────────────┴───────────┘     └─────────────────┴───────────┘
```

[Live WebAssembly demo](https://jostled-org.github.io/p3-demo/wasm/) ·
[Ratatui demo source](https://github.com/jostled-org/p3-demo) ·
[User guide](docs/GUIDE.md) · [API reference](https://docs.rs/panes)

## Calculate the first frame

Add the core crate to a Rust project.

```
cargo add panes
```

Paste this example into `src/main.rs`. Run it with `cargo run`.

```rust
use panes::{Layout, PaneError};

fn main() -> Result<(), PaneError> {
    let layout = Layout::master_stack(["editor", "chat", "logs"])
        .master_ratio(0.6)
        .resolve(80.0, 24.0)?;

    for panel in layout.panels() {
        println!("{} {:?}", panel.kind, panel.rect);
    }
    Ok(())
}
```

The editor takes 48 of the 80 columns. Chat and logs each get 32 columns and 12 rows.
Panes measures `x` and `y` from the top left. All four fields (`x`, `y`, `w`, `h`) use the units you pass to `resolve`.
You can use terminal cells, pixels, or logical points.

Use `panel.kind` to choose what to draw. If two panels share a kind, use `panel.id` to tell them apart.

## Change the layout

For a single frame, call `resolve` on the layout.
For a render loop, keep a `LayoutRuntime`. It tracks focus, reuses the compiled layout, and compares consecutive frames.

This example opens the terminal at the bottom of the stack.

```rust
use panes::{Layout, PaneError, Placement};

fn main() -> Result<(), PaneError> {
    let mut runtime = Layout::master_stack(["editor", "chat", "logs"])
        .master_ratio(0.6)
        .into_runtime()?;

    runtime.resolve(80.0, 24.0)?;
    runtime.add_panel_with("terminal".into(), Placement::End)?;
    runtime.resolve(80.0, 24.0)?;

    let diff = runtime.last_diff();
    println!("{} added, {} resized", diff.added.len(), diff.resized.len());
    Ok(())
}
```

The program prints `1 added, 2 resized`. Chat and logs shrink to eight rows each.
The logs panel also moves up, so `last_diff()` lists it under both `moved` and `resized`.

Your application maps input to actions. For example, `focus_direction_current` uses the last frame to move focus to a neighboring panel.
Use `snapshot` and `LayoutRuntime::from_snapshot` to save and restore panel order and focus.

## Choose a crate

The `panes` crate uses Taffy for Flexbox and Grid. It has no renderer or widget dependencies.
If you have your own renderer, draw directly from `panels()`.

| Crate | Target | Output |
|---|---|---|
| [`panes-ratatui`](panes-ratatui/README.md) | Terminal | `ratatui::layout::Rect` (`u16` cells) |
| [`panes-egui`](panes-egui/README.md) | egui | `egui::Rect` (`f32` points) |
| [`panes-femtovg`](panes-femtovg/README.md) | FemtoVG | `&panes::Rect`. Each panel has its own origin and clip. |
| [`panes-css`](panes-css/README.md) | HTML | CSS rules that let the browser calculate the layout. |
| [`panes-wasm`](panes-wasm/README.md) | JavaScript | `WasmRect` (`f64` coordinates) |
| [`panes-widgets`](panes-widgets/README.md) | All five adapters (FemtoVG by default) | 39 controls and a two-axis virtual grid with shared navigation and accessibility information. |
| [`panes-charts`](panes-charts/README.md) | All five adapters or headless | 10 chart and time navigation components with linked inspection, live updates, and bounded history. |
| [`panes-leptos`](panes-leptos/README.md) | Leptos CSR | Reactive layouts with optional `widgets` for controls and `charts` for SVG and Canvas 2D plots. |

## Define a custom layout

Panes has [13 presets](docs/GUIDE.md#presets), including sidebars, tabs, and dashboards.
Use [`layout!`](docs/GUIDE.md#layout-macro) to nest rows, columns, and grids.
In a row or column, `fixed` sets a size and `grow` divides the remaining space by weight.

This grid fits as many columns as possible with a minimum width of 200 pixels each.
At 960 pixels, four columns fit with 12-pixel gaps. The banner spans all four.

```rust
use panes::{PaneError, layout};

fn main() -> Result<(), PaneError> {
    let layout = layout! {
        grid(auto_fit: 200.0, gap: 12.0) {
            panel("metric-a")
            panel("metric-b")
            panel("detail", span: 2)
            panel("chart", rows: 2)
            panel("banner", full_width: true)
        }
    }?;

    let dashboard = layout.resolve(960.0, 540.0)?;
    for panel in dashboard.panels() {
        println!("{} {:?}", panel.kind, panel.rect);
    }
    Ok(())
}
```

Enable [`serde`](docs/GUIDE.md#serialization) to serialize snapshots, rectangles, and IDs.
To load layouts from files, enable [`toml`](docs/GUIDE.md#toml-configuration). It includes `serde`.

## Draw a frame with Ratatui

Add `panes-ratatui` to your Ratatui project.
The adapter rounds shared edges to the same cell boundary, so adjacent panels meet even at fractional widths.
This function labels each panel and reverses the colors of the focused label.

```rust
use panes::{PaneError, runtime::LayoutRuntime};
use ratatui::{Frame, style::Stylize, widgets::Paragraph};

fn draw(frame: &mut Frame<'_>, runtime: &mut LayoutRuntime) -> Result<(), PaneError> {
    let focused = runtime.focused();
    let panels = panes_ratatui::resolve(runtime, frame.area())?;

    for (panel, active) in panels.focused_panels(focused) {
        let label = Paragraph::new(panel.kind);
        let widget = match active {
            true => label.reversed(),
            false => label,
        };
        frame.render_widget(widget, panel.rect);
    }
    Ok(())
}
```

Read the focus before calling `resolve`. The returned frame borrows the runtime until you finish drawing.

## Further reading

- [Place, resize, and scroll panels](docs/GUIDE.md#runtime).
- [Anchor an overlay](docs/GUIDE.md#overlays) to a panel or the viewport.
- [Compare frames](docs/GUIDE.md#frame-diffing) and [animate layout changes](docs/GUIDE.md#animation).
- [Check what a snapshot saves](docs/GUIDE.md#snapshots).
- [Compare Panes with Ratatui and Taffy](benches/). Run `cargo bench -p panes --bench compare` from the repository root.

## License

Choose either the [MIT license](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE).
