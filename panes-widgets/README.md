# panes-widgets

Define a control once and render it in a terminal, a native GUI or a browser.
The application owns the models. A `Widget` captures their current appearance,
accessible state and keyed actions. Renderers take the same snapshot and
translate it to their platform's controls.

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

### Limit a caption to two lines

`TextFlow::Clamp(n)` wraps like `Wrap` and marks the last visible line with
an ellipsis only when another line is hidden. Explicit line breaks count.
A zero limit returns no lines. If the ellipsis alone is too wide, the
marked line is empty. The full label stays available for accessibility.

```rust
use panes_widgets::{Alignment, Label, TextFlow};

let caption = Label::new("North Coast Radio", Alignment::Start);
let lines = caption.lines(6., TextFlow::Clamp(2), |s| {
    Ok::<_, ()>(s.chars().count() as f32)
})?;
assert_eq!(lines, ["North", "Coast…"]);
# Ok::<(), ()>(())
```

Measure with the same font and scale used for drawing. The search assumes
prefix widths are nondecreasing. It probes progressively longer prefixes
and searches the last interval for the break. Clamping measures the final
text and ellipsis together.

## Render a widget

Enable the integrations you need on `panes-widgets`. The default is
`femtovg`. For example, a terminal application can use the following
dependency from a sibling checkout.

```toml
panes-widgets = { path = "../panes/panes-widgets", default-features = false, features = ["ratatui"] }
```

Every frame renderer takes a lookup function from a Panes `PanelId`
to an optional widget reference. The application key stays stable even
when the widget moves between panels. Here a single panel owns the view.
The same definition works with any combination of features.

```rust
use panes::Layout;
use panes_widgets::{Checkbox, Widget, Intent, Input};

let layout = Layout::row(["settings"])?;
let mut alerts = Checkbox::Checked;
let widget = Widget::checkbox(42, "Alerts", alerts).focused(true);
let lookup = |_: panes::PanelId| Some(&widget);

#[cfg(feature = "ratatui")]
{
    let area = ratatui::layout::Rect::new(0, 0, 32, 1);
    let frame = panes_ratatui::resolve_layout(&layout, area)?;
    let mut screen = ratatui::buffer::Buffer::empty(area);
    panes_widgets::render_terminal(&frame, &mut screen, lookup);
    assert_eq!(screen[(1, 0)].symbol(), "x");
}
#[cfg(feature = "css")]
{
    let (css, html) = panes_widgets::render_css(&layout, lookup);
    assert!(html.contains("checked"));
    assert!(css.contains("[data-pane-root]"));
}
#[cfg(feature = "wasm")]
{
    let resolved = layout.resolve(320., 48.)?;
    let html = panes_widgets::render_wasm(&resolved, lookup);
    assert!(html.contains("checked"));
}

let bounds = panes::Rect { x: 0., y: 0., w: 320., h: 48. };
if widget.input(bounds, Input::Activate) == Some(Intent::Toggle) {
    alerts.toggle();
}
assert_eq!(alerts, Checkbox::Unchecked);
# Ok::<(), panes::PaneError>(())
```

| Feature | Output | Input |
| --- | --- | --- |
| `ratatui` | `render_terminal(&frame, buffer, lookup)` or `frame.render_widget(&widget, area)` | `widget.terminal_input(area, input)` uses rounded cell boundaries. |
| `egui` | `render_egui(&frame, ui, lookup)` or `widget.show_egui(ui, rect)` | egui handles input. Apply returned `EguiEvent` keys, intents and optional edited text. |
| `femtovg` | `render_canvas(&frame, canvas, face, &skin, lookup)?` or `widget.draw(canvas, rect, face, &skin)?` | `widget.canvas_input(rect, input)` accounts for the slider track and its value label. |
| `css` | `render_css(&layout, lookup)` returns a stylesheet and matching HTML. The browser solves layout. | Native DOM elements with `bindWidgets`. |
| `wasm` | `render_wasm(&resolved, lookup)` returns positioned HTML using `panes-wasm` rectangles. Use a positioned parent of the resolved size and include `WIDGET_CSS`. | The same DOM binding as CSS. Resolve again on resize. |

For the web, serve `WIDGET_JS` as an ES module and call
`bindWidgets(root, (key, index, value, target) => { ... })` once on a stable
container. The returned function removes the listeners. Keep the key as a
decimal string until converting to a Rust `u64`. Pass the index and value
to `widget.web_action(index, value)?` on the snapshot that produced the
element. The host receives text separately with `Intent::Edit`. Keep
passwords out of logs. Browser markup includes only a masked placeholder.
With egui enabled, password snapshots also hold a private copy of the
draft for native editing. Drop snapshots when the frame is replaced.

Use `widget.node(bounds)` with `Focus` and set `focused` on the current
view. For composite controls, `navigate` moves between enabled parts
and `cursor` identifies the active part. Apply an `Intent` once to the
model, then refresh the snapshot. For example, `Expand(key)` calls
`tree.toggle(key)`, `Choose(key)` selects a row and `Set(value)` calls
`slider.set(value)?`. Hosts still decide when to show overlays, how to
validate edits, and which business action to run.

See `examples/shared/widgets.rs` for all 39 definitions and the example's
event handling. `tests/exporters.rs` exercises each renderer.

### Use a terminal theme

With the `ratatui` feature, convert a `palette-core` 0.16 palette once when
the theme changes. `TerminalStyle::from` accepts a borrowed `Palette` or
`ResolvedPalette`. Use the latter to supply your own fallback colors.

```rust
# #[cfg(feature = "ratatui")]
# {
use panes_widgets::{TerminalStyle, Widget};
use ratatui::{buffer::Buffer, layout::Rect};

let palette = palette_core::load_preset("catppuccin").unwrap();
let style = TerminalStyle::from(&palette);
let view = Widget::button(7, "Apply").focused(true);
let layout = panes::Layout::row(["actions"])?;
let area = Rect::new(0, 0, 32, 1);
let panels = panes_ratatui::resolve_layout(&layout, area)?;
let mut screen = Buffer::empty(area);
style.render(&panels, &mut screen, |_| Some(&view));
# }
# Ok::<(), panes::PaneError>(())
```

For one control, call `frame.render_widget(style.widget(&view), area)`.
The palette supplies base text and background, focus and selection surfaces,
and semantic colors. Accent uses `semantic.info`. Disabled and busy controls
use `base.foreground_dark`. You can override individual style fields before
drawing. The original `render_terminal` and `&Widget` paths keep their ANSI
defaults. No terminal backend is selected for the host.

### Style native rows and supply images

With `femtovg`, use the same `CanvasStyle` for drawing and input. The default
preserves the dimensions and focus ring used by `Widget::draw`. A filled
focus uses the accent color and `Skin::on_accent()` for text and marks.
The typeface scale multiplies the configured text size. Other dimensions
are in logical canvas units.

```rust
# #[cfg(feature = "femtovg")]
# fn draw(canvas: &mut femtovg::Canvas<impl femtovg::Renderer>, face: panes_widgets::Typeface,
#         logo: femtovg::ImageId, icon: femtovg::ImageId) -> Result<(), femtovg::ErrorKind> {
use panes::Rect;
use panes_widgets::{CanvasStyle, ChoiceMode, Choices, FocusStyle, Input, Intent, Item, RowImage, Skin, Tone, Widget};

let items = [
    Item::new(81, "North").with_value("18 ms"),
    Item::new(55, "South").with_value("Offline").with_tone(Tone::Error),
];
let stations = Choices::new(ChoiceMode::Sidebar, &items, Some(81)).unwrap();
let view = Widget::choices(2, "Stations", &stations).focused(true);
let area = Rect { x: 20., y: 76., w: 960., h: 176. };
let style = CanvasStyle {
    focus: FocusStyle::Fill,
    text_size: 28.,
    value_size: 22.,
    radius: 12.,
    label_gutter: 14.,
    icon_size: 24.,
    image_size: 56.,
    ..CanvasStyle::default()
};
style.draw_with_row_images(&view, canvas, area, face, &Skin::dark(), |widget, row| {
    match (widget, row) {
        (2, 81) => Some(RowImage::Original(logo)),
        (2, 55) => Some(RowImage::Icon(icon)),
        _ => None,
    }
})?;
assert_eq!(style.input(&view, area, Input::Touch(48., 120.)), Some(Intent::Choose(81)));
# Ok(())
# }
```

Use `style.draw` without images or `style.render` for a frame. The frame
method accepts a panel lookup followed by the image lookup. The host keeps
the image handles on the canvas that created them. Choices, multi-select
rows, menu entries and drawer links use their item keys even after a
reorder. Returning `None` leaves the full remaining width for the label.

Use `draw_with_images` and `render` for original-color images. The
`draw_with_row_images` and `render_with_row_images` variants also accept
`RowImage::Icon`. Only the icon's alpha channel matters. Transparent pixels
show the background, and opaque pixels take the same color as the text,
including on disabled rows and filled focus.

The name and value share one target. The value aligns to the end and takes
the space left by the name. When both are long, the value gets two fifths
of the available text width. Each side truncates independently with an
ellipsis. `Choices::node` and menu entries keep the full `name` and `value()`.
Web controls expose the value as an accessible description.

`Item::new` still creates a neutral row without a value. For struct literals,
use `..Item::new(key, name)` and `..CanvasStyle::default()` or supply the new
fields explicitly. Custom `Part` literals also need `value: None` for plain rows.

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

Use `Skin::dark()`, `Skin::light()` or custom semantic colors. `Widget::draw`
paints clipped controls, including checkmarks, switches, sliders and focus
rings. The lower-level `Skin::control` paints a clipped name/value row.
The host supplies icon glyphs, image handles, the canvas and frame submission.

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
cargo run --locked -p panes-widgets --no-default-features --features ratatui --example catalog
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
update the reading. Escape restores focus to North. Use the gallery's
layout selector to switch the 39 controls and the two-axis grid between CSS and WASM.
Try sorting the table, expanding the tree or adjusting the volume.
Overlay samples appear inline so they can be inspected together. The dashboard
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

## Data controls and interaction

Table and tree sorting and numeric predicates compare decimal digits, including
scientific notation. Keep byte counts as decimal strings across browser boundaries.
Handle `Value::Decimal` in addition to `Value::Number` when consuming predicates.
The former retains exact input for large and high-precision values. Unsupported
columns have passive headings. A filtered table can still sort source columns.

Use `Widget::structure` and `Part::accessible_name` for native accessibility
and reactive views. The web adapters emit table, grid and treegrid semantics.
Keep row identities keyed by the full row key, including when a virtual window
moves. An offscreen focused cell has no visible cursor or keyboard action.

* Pass date edits and step buttons to `DateTimePicker::apply`. The fixed offset
  survives day, hour and minute adjustments. Bounds disable unavailable steps.
* Construct `FilterEditor` with named, typed fields. Render `view`, then call
  `apply` with the intent, draft text and builder. An invalid draft remains open.
* Pair `Widget::grid_controls` with a grid. Send the toolbar actions to
  `Grid::apply`. Wheel, drag and keyboard handlers can send the same
  `Intent::Scroll` row deltas and `Intent::ResizeColumn` width deltas.
* Import `bindModal` from the widget module for a native HTML dialog. Pass
  the dialog, a dismissal callback and an optional lookup for a replaced
  opener. Call open or close as the model changes and dispose on unmount.

For browser grids, call `bindGrid(root, dispatch)` on a stable container. The
callback receives the widget key as a string, an optional column index and
a signed delta. An absent column means scroll by rows. A column means resize
it by that many logical units. Redraw synchronously for focus restoration by
row key. The binding supports wheel scrolling, Page Up and Page Down, dragging
the right edge of a cell and Shift+Left or Shift+Right. Call the returned
function on unmount.

## Large sparse grids

Use `VirtualGrid` for independently ordered row and column keys. The host
owns the values and supplies uniform dimensions in panel coordinates.
Call `set_layout` when the panel changes size. A partial final row or
column counts as visible. The two header dimensions may be zero.

```rust
use panes::Rect;
use panes_widgets::{CellKey, Direction, GridHit, GridLabel, GridLayout, Input, Motion, VirtualGrid};

let keys: Box<[_]> = (0..50_000).collect();
let mut grid = VirtualGrid::new(&keys, &keys, GridLayout {
    bounds: Rect { x: 0., y: 0., w: 310., h: 210. },
    row_height: 10., column_width: 10.,
    row_header_width: 10., column_header_height: 10.,
})?;
grid.scroll_to(100, 900);
grid.set_focus(Some(CellKey { row: 100, column: 929 }))?;
grid.navigate(Motion::Step(Direction::Right));
assert_eq!(grid.view().visible_columns(), 901..931);

let frame = grid.view().frame(82, "Comparison", |hit| match hit {
    GridHit::RowHeader(key) | GridHit::ColumnHeader(key) =>
        Some(GridLabel::new(key.to_string())),
    GridHit::Cell(key) if (key.row + 800) % 50_000 == key.column =>
        Some(GridLabel::new("●")),
    GridHit::Cell(_) => None,
});
assert_eq!(frame.tiles().count(), 20 + 30 + 600);
if let Some(event) = frame.input(Input::Activate) {
    let activated = grid.apply(event.action);
    grid.select(activated)?;
}
assert_eq!(grid.selected(), Some(CellKey { row: 100, column: 930 }));
# Ok::<(), panes_widgets::VirtualGridError>(())
```

`view()` borrows the model. Use its lazy `cells()`, `row_headers()`,
`column_headers()` and `hit(x, y)` for custom drawing. `frame` owns only
visible labels and geometry. Its callback runs once per visible item,
including empty slots. Supply a `GridLabel` with a custom accessible name,
tone or empty glyph where needed. Give each pane a distinct frame key.

| Host | Render one panel |
| --- | --- |
| Ratatui | Use integral buffer coordinates and `frame.render_widget(grid_frame.terminal(style), area)`. |
| egui | Call `grid_frame.show_egui(ui)` with bounds in UI points and route its optional `GridEvent`. |
| FemtoVG | Call `grid_frame.draw(canvas, face, &skin, text_size)?` in the panel's coordinate system. |
| CSS | Return `Some(grid_frame.html())` from the panel lookup in `panes_css::render_html`. Use the measured content size. |
| WASM | Use the same fragment in `panes_wasm::render_html` with the panel's resolved bounds. |
| Leptos | Pass a reactive `Arc<GridFrame>` and an event callback to `panes_leptos::VirtualGridView`. |

For terminal and canvas input, pass completed pointer, touch, movement or
activation events to `grid_frame.input`. Send `GridAction::Navigate` for
paging and `GridAction::Scroll` for wheel deltas. Route by `GridEvent.key`
and publish a new frame after applying the action. Activation focuses a
visible pair and returns it to the host. Selection is explicit. Scrolling
leaves focus intact and offscreen focus cannot activate.

For DOM output call `bindVirtualGrid(panel, dispatch)` from `WIDGET_JS`
on a stable container per pane. The callback receives the instance key
and an action with type `resize` (width, height), `navigate` (key),
`scroll` (rows, columns) or `activate` (row, column). Keep keys as decimal
strings or BigInts. Redraw synchronously and call the returned disposer on
unmount. Style the grid with `--grid-header`, `--grid-focus`,
`--grid-selected`, `--grid-selected-ink` and `--grid-{accent,success,warning,error}`.
See [the browser gallery](examples/browser/app.js) for both layout paths.

`refresh` replaces both orders atomically. Check `GridLoss.focus` and
`GridLoss.selection` for a removed pair and the missing axis. The host
chooses the fallback. To link panes, pass `first_cell()` to the other
pane's `scroll_to_cell` when present and copy `selected()` with `select`.
`set_focus` and `reveal` can be used independently. Each grid clamps to
its own panel and rejects unknown keys.

## Composite navigation

Adapters translate platform keys into `Intent::Navigate { from, motion }`.
`from` identifies the focused row key and zero-based data column. Use
`None` to start from the model cursor. Navigation keeps focus separate from
selection. Use `Widget::active_cell` to expose the new focus and
`Widget::activate_cursor` for its default action.

Pass the intent to `Grid::apply` or `Tree::apply`. Pass both the intent and
draft text to `Choices::apply`. Publish a new widget snapshot after applying
the action. Handle a command's `Intent::Choose(key)` in the application.
The [Leptos adapter](../panes-leptos/README.md) manages browser focus and
accessibility attributes for these operations.
