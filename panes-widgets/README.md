# panes-widgets

Use the same control behavior in a browser or on a native canvas.
`panes` resolves bounds. The widget models track interaction and return
changes keyed by application IDs. The host chooses how each control looks
and which changes to persist.

## Migrate from the standalone crate

This workspace includes `panes-widgets` 0.1.0 from revision `3da473d`.
Existing `panes_widgets` imports work with the default `femtovg` feature.
For a sibling checkout, point all Panes dependencies at the same source
so the host and widgets share one `Rect` type. Adjust paths relative to
the consuming manifest.

```toml
[dependencies]
panes = { path = "../panes" }
panes-femtovg = { path = "../panes/panes-femtovg" }
panes-widgets = { path = "../panes/panes-widgets" }
```

## Use the shared behavior without a GPU

Set `default-features = false` on `panes-widgets` and omit the canvas
adapter. This leaves `panes`, `thiserror` and `time` as direct runtime
dependencies. Use the full label for accessibility even when the visual
label is shortened.

```rust
use panes::Rect;
use panes_widgets::{Action, Role, fit_text_with};

let bounds = Rect { x: 20., y: 40., w: 48., h: 24. };
let play = Action::new(bounds, "Play now", 1);
let edit = Action::new(bounds, "Edit", 2);
let (prior, next) = (Some(2), Some(1));
assert!(play.needs_redraw(prior, next) && edit.needs_redraw(prior, next));
assert_eq!(play.activate(next), Some(&1));
assert_eq!((play.role(), play.label), (Role::Button, "Play now"));

// Supply the host renderer's measurement function. Here each cell is 8 px.
let label = fit_text_with(play.label, bounds.w, |s| Ok::<_, ()>(s.chars().count() as f32 * 8.))?;
assert_eq!(label, "Play…");
# Ok::<(), ()>(())
```

`Fit::Contain` centers a complete image. `Fit::Cover` fills the area and
requires clipping. Call `Fit::bounds` with the destination and source size.

## Connect a host

Keep one `Focus` per view. Each frame, give it nodes in reading order,
back to front. Use stable, unique keys across all layers, including when
data moves or a control resizes. Keep selection separate from focus.

```rust
use panes::Rect;
use panes_widgets::{Focus, Input, Kind, Node, Toggle};

let bounds = Rect { x: 10., y: 16., w: 120., h: 36. };
let mut sound = Toggle::default();
let mut focus = Focus::default();
let nodes = [Node::new(42, bounds, "Sound", Kind::Switch).with_value("false")];
let change = focus.route(&nodes, Input::Touch(24., 32.));
assert_eq!(sound.apply(42, change), Some(true));
assert_eq!(focus.current(), Some(42));
assert!(change.invalidates(42));
```

| Host event | Shared input |
| --- | --- |
| Completed click or tap | Deliver one `Pointer(x, y)` or `Touch(x, y)` in layout coordinates. Suppress any duplicate synthetic click. |
| Tab or Shift+Tab | Use `Next` or `Previous`. If the browser moves focus, forward the resulting `Focus(key)` instead. |
| Arrows or directional pad | Use `Move(direction)` between nodes, or the active model's navigation method inside a list, tree, grid or slider. |
| Enter or Space on a button | Send `Activate` once. Use `Repeat` for held activation keys. Leave text entry to the editor. |
| Escape or explicit close | Route `Escape` or call `dismiss` for the top overlay. Cancel any uncommitted draft in the affected model. |
| Window focus loss | Send `Blur`. Forward the current platform focus key when focus returns. |

Publish the full `Node::name`, `kind`, resolved bounds, `value()`, `state`,
selection, expansion, supported `actions()` and current focus to the platform.
Busy, disabled and empty controls suppress activation. Read-only fields
allow focus. Mark failed validation as invalid and provide the error text.
Apply the returned action once and rebuild nodes with updated values.
Redraw keys flagged by `Change::invalidates` plus any changed data, geometry
and newly exposed background. Use `Toasts::announce` for a live region.

- **Browser** — Use native elements for editing, selection, clipboard,
  composition and accessibility. Forward committed input. Avoid intercepting
  editing or IME keystrokes. Keep DOM focus synchronized with the model.
- **Native** — Supply text services, clipboard, caret movement, selection
  painting and the accessibility bridge. Convert platform ranges to UTF-8
  byte offsets. Use `TextInput::compose` for preedit, then
  `finish_composition`, validate on `commit`, or `cancel` the draft.
  Use `display()` for password painting and a static field name for speech.
  Only the application should read `text()` or the committed secret.
- **Both** — Recompute bounds on resize or text scaling. Use `window` for
  scrolling, clip each viewport and draw overlays above it. Associate
  children with `Node::inside`, call `Focus::open` with the current nodes,
  then `reposition` after layout. A modal needs a focus target. Dismissal
  restores the opener or the first available node if it disappeared.
  Menus consume outside taps. Tooltips and passive notices leave focus alone.

## Control catalog

The numbers match the terminal and browser galleries. Each entry exercises
a public model. Hosts supply content, styling, data updates and application
actions. Several controls share a model with different interaction rules.

| Entries | Public API and host choices |
| --- | --- |
| 01–03 Label, button, icon button | Measure with the active font for `Label`. Use `Node` with `Kind::Button` or `IconButton` with a host icon and a nonempty name. |
| 04–08 Text input, checkbox, switch, dropdown, tooltip | Use `TextInput::single`, `Checkbox`, `Toggle`, `Choices` in select mode and `Tooltip`. Supply validation, hover and focus. |
| 09–11 Sidebar, tabs, dialog | Use sidebar or tabs mode on `Choices`. Render collapsed destinations with their full names available. Use `Overlay::dialog` with a close action. |
| 12–15 Toast, badge, loading, empty state | Queue `Toasts`, show `Badge` text, pass reduced motion and a clock to `Loading`, and wire the `EmptyState` recovery key. |
| 16–20 Table, tree, details, progress, metric | Supply keyed rows to `Table` and branches to `Tree`. Measure `key_values` with one font. Use `Progress` and `Metric` for values and units. |
| 21–25 Radio, number, password, combobox, multi-select | Use radio or combobox mode on `Choices`, `NumericInput` with integral ticks and decimal precision, `TextInput::password` and `MultiSelect`. |
| 26–28 Date/time, slider, text area | `DateTimePicker` accepts RFC 3339 with an explicit UTC offset and compares instants. Hosts resolve named zones. Pass track coordinates to `Slider` and a viewport to `TextInput::multiline`. |
| 29–33 Breadcrumbs, context menu, accordion, command palette, drawer | Put hidden `Breadcrumbs` in a menu. Supply `ContextMenu` items and an opener, choose the `Accordion` expansion policy, map command-mode `Choices` keys to actions and set `Overlay::drawer` modality. |
| 34–36 Grid, tree grid, log | Draw `Grid::window` with the configured column widths. Use multi-column `Tree` branches for sibling sorting. Feed a bounded `LogViewer` and draw its visible lines. |
| 37–39 Timeline, pagination, filter builder | Supply timestamped `Event` data to `Timeline`, set the result count on `Pagination`, and use `FilterBuilder` to validate and emit a conjunction of typed predicates. |

## Draw on a FemtoVG canvas

Use `Skin::dark()`, `Skin::light()` or custom semantic colors. `Skin::control`
paints a clipped name/value row with room for its focus ring. Supply your
own icons, checkmarks, tracks, charts and other control-specific content.
The host owns image handles, the canvas and frame submission.

Use `Typeface::load` for a file or `Typeface::from_bytes` for embedded
font data. Copy the face with `with_weight(600.)` for a variable font
or `with_tabular_digits()` for changing numeric labels. The latter centers
each ASCII digit in a cell as wide as the widest digit. `width` measures
untruncated text. `label` uses the same scale, weight and spacing to fit
and draw it. The original `fit_text` accepts FemtoVG measurement errors.

Draw the `surface` and `image` first. The image uses the rounded, local
clip from `panes-femtovg`. For the focused action, draw `focus_frame`
after leaving the clip. Reserve twice the stroke width outside each edge
for the separator and accent. Colors come from `palette-core`.

## Run the examples

From the workspace root, run `catalog` for 39 pairs of example states.
The native `dashboard` filters a table, opens details, updates a metric and
restores focus. It writes `filtered.ppm`, `details.ppm` and `restored.ppm`.
The original `gallery` takes a TrueType font and the displayed time.
It supplies a 2 × 2 RGBA image and caption and writes a 640 × 240
binary PPM to `gallery.ppm`. The optional theme defaults to dark.
An offscreen graphics adapter is required for the gallery and pixel test.

```sh
cargo test --locked -p panes-widgets
cargo test --locked -p panes-widgets --no-default-features
cargo run --locked -p panes-widgets --no-default-features --example catalog
cargo run --locked -p panes-widgets --example dashboard
cargo run --locked -p panes-widgets --example gallery -- panes-widgets/tests/fonts/lexend.ttf 19:42 light
```

### Browser gallery

Install the WebAssembly target and a CLI matching the workspace lockfile.
Serve `target/widgets-web` as static files over HTTP after building.

```sh
rustup target add wasm32-unknown-unknown
version=$(cargo tree --locked -p wasm-bindgen --target wasm32-unknown-unknown --depth 0 --prefix none --format '{p}' | awk 'NR == 1 {print substr($2, 2)}')
cargo install wasm-bindgen-cli --locked --version "=$version"
bash panes-widgets/examples/browser/build.sh
```

Search for “north”, press Down and Enter, then Down and Enter again to
update the reading. Escape restores focus to North. The gallery cards
switch between the two states produced by each Rust sample. The dashboard
uses the same Rust model as the canvas example. The WebKit test serves
these files inside the browser process and checks keyboard, pointer and
touch input, text scaling, resize and focus restoration.

```sh
npm install --no-save --ignore-scripts --prefix target/widget-tools playwright-core@1.57.0
target/widget-tools/node_modules/.bin/playwright-core install webkit
PLAYWRIGHT_CORE="$PWD/target/widget-tools/node_modules/playwright-core" node panes-widgets/tests/browser.mjs target/widgets-web
```

### Frame benchmark

Run `cargo bench --locked -p panes-widgets --bench frames`. The grid scrolls
through 100,000 three-cell rows. The log appends one line per frame into
a full 4,096-line ring. Each row is 24 pixels high. After 128 warmup frames,
the benchmark checks the row count and measures 1,000 frames, including
text measurement, drawing and flushing to FemtoVG's void renderer.
GPU execution and presentation are excluded.

One release run on macOS arm64 gave these results. Allocation counts
are totals across the measured frames and include the renderer.

| View | Viewport | Rows/frame | Allocations | Reallocations | Mean CPU time/frame |
| --- | --- | ---: | ---: | ---: | ---: |
| Grid | 1280 × 720 | 30 | 631,000 | 155,000 | 98.4 µs |
| Log | 1280 × 720 | 30 | 211,000 | 183,000 | 72.5 µs |
| Grid | 1280 × 1080 | 45 | 946,000 | 231,000 | 148.6 µs |
| Log | 1280 × 1080 | 45 | 316,000 | 274,000 | 109.7 µs |

The bundled Lexend test font is distributed under the SIL Open Font License
in `tests/fonts/Lexend-OFL.txt`.
