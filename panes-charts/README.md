# panes-charts

Resolve data into a chart inside a Panes panel. The default build depends only on
`panes` and `thiserror`. The application owns input, history, accessibility publication
and presentation. A `Scene` contains the plot rectangle, axes, ticks, clipped marks,
legend, hit targets and accessible descriptions for a single frame.

```rust
use panes::Rect;
use panes_charts::{Chart, DefaultLabels, Item, Kind, Sample, Series, Value};

let base = 1_u64 << 53;
let data = [Sample::bytes(0., base), Sample::bytes(1., base + 1), Sample::gap(2.)];
let series = [Series::new(7, "Archive", &data)];
let mut chart = Chart::new("Capacity", Kind::Line, &series);
chart.byte_origin = base;
chart.unit = "B";
chart.selected = Some(Item::Sample(7, 1.));
let bounds = Rect { x: 30., y: 20., w: 640., h: 200. };
let scene = chart.resolve(bounds, &DefaultLabels)?;
let item = scene.selected().unwrap();
assert_eq!(scene.hit(item.anchor).unwrap().value, Value::Bytes(base + 1));
assert!(item.description.contains("9007199254740993 B"));
# Ok::<(), panes_charts::ChartError>(())
```

## Components

| Component | Data and behavior |
| --- | --- |
| 01 Line | Shared axes and legend for visible series. Missing readings break the line. |
| 02 Sparkline | The same samples and hit targets without axes or headings. |
| 03 Bar | One or more series, grouped by x. Choose horizontal or vertical orientation. |
| 04 Gauge | Supply a bounded range and a value. Bands, unknown readings and excursions beyond the range remain visible. |
| 05 Area | Fill each contiguous segment to the supplied baseline. |
| 06 Stacked | Bars or areas in input series order. Percentage mode normalizes positive and negative totals separately. Zero totals stay zero. |
| 07 Donut | Nonnegative weights, with proportions in target descriptions. Use one series per independently hidden category. Zero totals and very small slices remain inspectable by key. |
| 08 Heatmap | Each series is a row. Supply categories to include columns with no samples. |
| 09 Topology | Supply keyed nodes with positions and status, plus endpoint IDs. Isolated nodes remain visible. |
| 10 Selector | Pass a copy of a shared window. Use the two handles and the selected interval to edit its range. |

Series keys are unique even when hidden. Use stable x values for sample identity.
Numeric and time coordinates are finite `f64` values. For high-resolution timestamps,
subtract a common integer epoch before conversion. Category positions are zero-based
indices into the supplied labels. Implement `Labels` to choose units, time-zone
formatting and text measurement. The default assumes an average glyph width.
Use the same font and logical scale for measuring and painting.

Samples are sorted by x. At duplicate coordinates the last input wins. Missing and
non-finite readings create gaps. Missing values use a cross, unavailable values a dash
and stale readings a ring. Zero is a real reading. Empty domains default to 0…1.
Constant domains expand on both sides where representable. Invalid explicit domains
return an error. Bar axes include zero unless overridden. Set `x_range` and `y_range`
to keep scales fixed across refreshes. Include a neighboring sample on either side of
a zoomed line when the viewport cuts through a segment.

For byte readings, keep the original `u64` through selection and formatting.
`byte_origin` is subtracted as an integer before converting the difference for
projection. Choose it near the data when one-byte differences matter. Domain
endpoints, baselines and thresholds are relative to that origin. Use zero for
absolute totals, fractions or stacks. Keep keys and exact counts as Rust integers,
BigInts or decimal strings across JS boundaries.

## Compose one frame

Resolve the host layout once. Dispatch each panel by `PanelId` to either its widget
or its scene. The mixed example uses a checkbox to filter series and a metric to
report the selected value. Both widgets and charts follow the same host focus order.

| Feature | Host call |
| --- | --- |
| `femtovg` | Draw with `scene.draw(canvas, font_id)?`. The caller supplies the font and flushes the frame. |
| `egui` | Pass the panel in painter coordinates, including the UI origin, and call `scene.paint(ui.painter())`. |
| `ratatui` | Call `scene.terminal(area, buffer)`. Use `terminal_hit` with the same rounded panel. The logical scene maps to cells, so several samples can share one cell. |
| `css` | Pair `panes_css::emit` with `render_css(&layout, lookup)`. Use the browser's panel size when resolving the scene. |
| `wasm` | Call `render_wasm(&resolved, lookup)` inside a positioned container. Recompute on resize. |
| `widgets` | Use `scene.node(key)` for the shared focus order and `target.metric(key, name)` for exact formatted values. |

Both web lookups return trusted HTML fragments such as `Some(scene.svg())` or
`Some(widget.html())`. The SVG escapes caller labels. Transform pointer coordinates
through its view box before hit testing. Both web modes use the same Rust model.
The public marks, clips, formatter and target data also support reactive hosts that
own their DOM. The [Leptos adapter](../panes-leptos/README.md) uses the same scene.

## Input and live updates

Use one `Inspection` per chart. Route normalized pointer or touch events once,
and send Next, Previous, Activate, Escape or Blur for keyboard operation. Publish
the scene summary and the current target description to the accessibility bridge.
Arrow navigation visits each target, including colliding events. The target anchor
positions a tooltip. Hosts choose how to present the tooltip and focus indicator.
Each input resolves against the current scene, even if the key is unchanged.
For updates between inputs, retain the item key and read `scene.find(key)` on
each new frame. This picks up corrections without replaying a selection.

The no-data summary describes the plotted data. A visible segment can cross
the viewport without either endpoint in view. Thresholds, annotations and
events remain inspectable on an empty plot. A donut reports a zero total only
when at least one weight was measured. Missing weights have no percentage.

Share one `Window` across charts, apply each command once and redraw on change.
Set each time axis to its range and cursor. Use `project`, `unproject` and
`nearest` to inspect charts of different widths and sample rates. Presets follow
new data. Absolute edits, handle adjustments, pan and zoom freeze the range.
Call `update` as history changes. A false result indicates expired coverage.
Latest resumes following and Reset restores the full retained range.

```rust
use panes_charts::{Command, Domain, History, Sample, Window};

let mut history = History::new(4096)?;
for i in 0..4096 {
    history.push(Sample::new(i as f64, (i % 100) as f64))?;
}
let mut window = Window::new(Domain::new(0., 4095.)?);
window.apply(Command::Preset(600.))?;
let visible = history.visible(window.range(), 160);
assert!(visible.len() <= 11 * 160);
# Ok::<(), panes_charts::ChartError>(())
```

The optional history ring indexes extrema and discontinuities. Append and
correction take logarithmic time without allocating after construction. Inserting
a new out-of-order timestamp shifts later samples. A full ring discards samples
older than the retained window. Pass `visible` the plot width in pixels or cells
before resolving dense series. A column retains endpoints, extrema, the first
and last stale samples, and intervening breaks. The bound is seven samples per
column without stale readings and eleven with them. Multiple stale intervals
in a single column can coalesce. More than one threshold transition
can share a pixel. For exact inspection use `crossings` or `crossings_from`, which
scan the requested time interval lazily. Use `get` to step through the raw data.

## Run from the workspace

```sh
cargo run --locked -p panes-charts --no-default-features --example minimal
cargo run --locked -p panes-charts --all-features --example chart_gallery
cargo test --locked -p panes-charts --all-features
cargo bench --locked -p panes-charts --bench history
```

The native gallery prints Ratatui frames and egui shape counts and writes ten
FemtoVG PPM files in the working directory. It needs a graphics adapter and uses
the widget gallery's offscreen helper through a relative symlink. Lexend is bundled
under the SIL Open Font License in `examples/shared`.

For the browser, install the wasm32 target and a wasm-bindgen CLI matching
Cargo.lock. Build the gallery, then serve `target/charts-web` over HTTP or run
the WebKit test directly.

```sh
bash panes-charts/examples/web/build.sh
npm install --no-save --ignore-scripts --prefix target/widget-tools playwright-core@1.57.0
target/widget-tools/node_modules/.bin/playwright-core install webkit
PLAYWRIGHT_CORE="$PWD/target/widget-tools/node_modules/playwright-core" node panes-charts/tests/browser.mjs target/charts-web
```

Switch layouts and themes, filter West out of the dashboard and inspect North.
On the range selector, Shift+Right moves the start. Append a sample and verify
the end stays fixed. Choose Live to follow new readings again.

### Benchmark results

One macOS arm64 release run averaged 10,000 appends to a full ring and 50
frames per case. Every append loop had zero allocations. A frame includes
visible sample extraction, chart resolution, labels and hit targets. It excludes
backend drawing and frame submission. Retained bytes cover the fixed sample
and index arrays. The allocation and reallocation counts are per frame.

| History | Width | Retained bytes | Append ns | Frame µs | Allocations | Reallocations | Points |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4,096 | 160 | 622,592 | 192 | 137 | 1,662 | 998 | 323 |
| 4,096 | 640 | 622,592 | 184 | 492 | 6,478 | 3,888 | 1,283 |
| 4,096 | 1,280 | 622,592 | 186 | 965 | 12,882 | 7,731 | 2,562 |
| 65,536 | 160 | 9,961,472 | 258 | 172 | 1,922 | 1,161 | 378 |
| 65,536 | 640 | 9,961,472 | 255 | 594 | 6,735 | 4,048 | 1,337 |
| 65,536 | 1,280 | 9,961,472 | 258 | 1,134 | 13,135 | 7,895 | 2,616 |
| 262,144 | 160 | 39,845,888 | 300 | 256 | 2,740 | 2,047 | 551 |
| 262,144 | 640 | 39,845,888 | 298 | 726 | 7,548 | 5,566 | 1,510 |
| 262,144 | 1,280 | 39,845,888 | 289 | 1,304 | 13,951 | 10,260 | 2,790 |
