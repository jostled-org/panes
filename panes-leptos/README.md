# panes-leptos

Use Panes layouts, controls and charts in a Leptos client-side application.
The adapter targets Leptos 0.8 with CSR enabled, tested with 0.8.23.
The default build provides layouts. Enable `widgets`, `charts` or both.
The browser dependency graph excludes native rendering backends.

## Compose a layout

`CssPanels` uses the structure from `panes_css::skeleton` and the rules from
`panes_css::emit`. The browser sizes the children. Give each layout a unique
scope number, a sized parent and a browser with CSS `@scope` support.
A panel callback can return any Leptos view. Use `.into_any()` when variants
have different types.

```rust
use leptos::prelude::*;
use panes::{Layout, PaneError, PanelId};
use panes_leptos::{CssPanels, STYLES};

fn dashboard() -> Result<impl IntoView, PaneError> {
    let layout = Layout::row(["filter", "summary"])?;
    let filter = layout.tree().panels_by_kind("filter").first().copied();
    let panel = move |id: PanelId| match Some(id) == filter {
        true => view! { <input type="search" aria-label="Filter"/> }.into_any(),
        false => view! { <p>"Station status"</p> }.into_any(),
    };
    Ok(view! {
        <style>{STYLES}</style>
        <div style="height:10rem"><CssPanels layout=layout scope=1 panel=panel/></div>
    })
}
```

For exact positioning, wrap `ResolvedPanels` in `Measure`. Resolve the layout at the
reported CSS width and height and publish a new `Arc<ResolvedLayout>` to the
frame signal. Panes supplies rectangles. The adapter adds the origin, clips
each panel and hides zero-area panels. Stable `PanelId` values preserve children.
The measured wrapper uses size containment to prevent child layout from changing
its dimensions. Resize observers and pixel density listeners follow the mounted
view's lifetime. See `make_layouts` in [the gallery](examples/leptos_gallery.rs).

### Change panel sizes at viewport breakpoints

`AdaptiveCssPanels` mounts the first layout's children once. Scoped CSS
media queries change their geometry as the viewport crosses each width.
This keeps a focused workspace input, its value and its text selection
in place. Each nested layout needs its own scope number.

```rust
use leptos::prelude::*;
use panes::{Layout, PaneError, PanelId, fixed, grow};
use panes_leptos::AdaptiveCssPanels;

fn dashboard() -> Result<impl IntoView, PaneError> {
    let row = |width| Layout::row_with([("rail", fixed(width)), ("work", grow(1.))]);
    let narrow = row(0.)?;
    let rail = narrow.tree().panels_by_kind("rail").first().copied();
    let breakpoints = [(0, narrow), (800, row(192.)?)];
    let panel = move |id: PanelId| match Some(id) == rail {
        true => view! { <strong>"Stations"</strong> }.into_any(),
        false => view! { <input aria-label="Filter stations"/> }.into_any(),
    };
    Ok(view! {
        <div style="height:10rem">
            <AdaptiveCssPanels breakpoints=breakpoints scope=12 panel=panel/>
        </div>
    })
}
```

Pass a nonempty list of strictly increasing widths in CSS pixels.
The first layout is the fallback below the second width. With one entry,
that layout applies at every width. Sizing, gaps and row or column direction
may change. Keep the same panel IDs, kinds, order and wrapper nesting.
For example, a zero-width rail keeps its children mounted. The host manages
modal content and keyboard access to collapsed controls.

The component sends invalid configurations to the nearest Leptos
`ErrorBoundary` before building children. To check the rules directly,
call `scoped_adaptive_css(&[(0, &narrow), (800, &wide)], scope)`.
It returns `Result<String, AdaptivePanelError>` and reports the zero-based
index of a bad width or incompatible layout.

## Bind controls

For two-axis sparse data, enable `widgets` and use `VirtualGridView`.
Build a `panes_widgets::VirtualGrid` and publish a `Signal<Arc<GridFrame>>`
through the component's `frame` prop. In `on_action`, route the `GridEvent`
by instance key, apply its action and rebuild the visible frame. The grid
keeps one tab stop and identifies the active cell by both full-width keys.
Use `Measure` to update the layout on resize. The
[matrix example](examples/gallery/matrix.rs) shows reordering and removal.

Keep application data in Rust. Create one reactive `Arc<Widget>` snapshot per
control. Pass it as `Control`'s `view` and handle `ControlEvent` in `on_action`.
Apply the typed `Intent` to the model, then publish a fresh snapshot. The
key and intent use the original Rust integers. Editors supply draft text
separately. Avoid logging `event.text`, which can contain passwords.

```rust
# #[cfg(feature = "widgets")]
# fn example() -> impl leptos::prelude::IntoView {
use leptos::prelude::*;
use panes_leptos::{Control, ControlEvent};
use panes_widgets::{Checkbox, Intent, Widget};
use std::sync::Arc;

let alerts = RwSignal::new(Checkbox::Checked);
let snapshot = Signal::derive(move || {
    Arc::new(Widget::checkbox(u64::MAX, "Alerts", alerts.get()))
});
let action = Callback::new(move |event: ControlEvent| {
    if event.intent == Intent::Toggle {
        alerts.update(|value| { value.toggle(); });
    }
});
view! { <Control view=snapshot on_action=action/> }
# }
```

The browser owns caret position, selection and composition until a draft commits.
Password fields start empty. Keep the same control type and key for each signal.
Use a keyed Leptos `For` for reorderable lists of controls. Table rows follow
application keys. The virtual grid keeps visible keys in reusable row views.
Scrolling a focused key out of view returns focus to the grid. Wheel and
Page Up/Down scroll, and Shift+Left/Right resizes the active column.
`Widget::grid_controls` provides equivalent buttons for touch.

The host owns menu, drawer and dialog visibility. Wrap modal content in
`Modal`, supply the `open` signal and clear it on dismissal. The native dialog
contains focus and restores the opener when it is still mounted.

### Composite keys

`Control` maps key events to shared intents. Forward each event to
`Choices::apply(event.intent, &event.text)`, `Tree::apply(event.intent)` or
`Grid::apply(event.intent)` and publish the updated snapshot. If you match
intents exhaustively, include the new `Intent::Navigate` variant.
The [gallery model](examples/gallery/fixtures.rs) demonstrates this binding.

| Control | Behavior |
| --- | --- |
| Tabs | Left and Right wrap past enabled tabs. Home and End move to the ends. Enter or Space activates the focused tab. |
| Tree | Up and Down move among visible items. Right expands or enters a branch. Left collapses it or returns to its parent. Home and End move to the ends. |
| Tree grid | Right expands a closed branch or advances a cell. Left returns to the first column before navigating the hierarchy. Up and Down keep the column where possible. Enter toggles a branch in its first cell. |
| Grid | Arrows move by cell. Home and End move within a row. Control+Home and Control+End reach the dataset ends. Page keys move by a viewport. |
| Combobox and commands | Up and Down navigate results, Enter commits and Escape cancels. The editor keeps focus, native caret keys and IME composition. |
| Context menu | Up and Down wrap. Home and End reach the extremes. Enter or Space chooses. Escape dismisses. Mount the menu from a focused opener and unmount on choice or dismissal to restore focus. |

Tabs, menus and grids use roving tabindex. Trees and editable lists expose the
active item through `aria-activedescendant`. Key handling stays inside the control.

## Inspect charts

Resolve a `panes_charts::Chart` in the `on_resize` callback or a reactive effect.
Publish an `Arc<Scene>` through `ChartView`'s `scene` signal. Choose
`Surface::Svg` to inspect marks or `Surface::Canvas` for dense series.
Both consume the same clipped geometry and accessible descriptions. Apply
`theme_style(theme)` to a common ancestor and use that theme when resolving
scenes. `STYLES` uses `--pl-bg`, `--pl-ink`, `--pl-grid`, `--pl-accent` and
`--pl-alert`.

For widgets, set `--pl-success` and `--pl-warning` on the same ancestor,
for example `style="--pl-success:#198754;--pl-warning:#a15c00"`.
Success defaults to `--pl-accent`. Warning inherits the surrounding text
color. Error uses `--pl-alert`. These properties also work in widgets-only
builds and leave the five chart theme roles unchanged.

Handle `ChartEvent::Inspect` by item and data coordinate. Pointer, touch
and arrow keys share hit targets. Enter selects, Escape clears. The range
selector accepts drags and Left/Right arrows. Hold Shift to move the start
or Alt to move the end. Apply `Navigate` commands to one shared `Window`.
Resolve each chart at its own width. Updating a scene emits no navigation
events. Handle `Failure` to report a canvas error. The [plots example](examples/gallery/plots.rs)
links two widths, holds a fixed range on append and resumes live updates.
The [stream example](examples/gallery/stream.rs) downsamples a fixed ring
using `History::visible` before resolving a chart.

## Migrate from HTML helpers

Keep existing HTML and `bindWidgets` code for hosts that own a separate DOM
subtree. In a Leptos subtree, replace generated markup and manual event
binding with `Control` and `ChartView`. Reuse the same models and intent
handlers. Leptos manages the DOM and listeners. The gallery's HTML only
loads the generated WASM module.

## Run the gallery

From the workspace root, install the WASM target and matching wasm-bindgen CLI.
The build script writes four separate sites. Serve `target/leptos-web/both`
over HTTP to explore the combined app, or run the WebKit tests directly.

```sh
rustup target add wasm32-unknown-unknown
version=$(cargo tree --locked -p wasm-bindgen --target wasm32-unknown-unknown --depth 0 --prefix none --format '{p}' | awk 'NR == 1 {print substr($2, 2)}')
cargo install wasm-bindgen-cli --locked --version "=$version"
bash panes-leptos/examples/gallery/build.sh
npm install --no-save --ignore-scripts --prefix target/widget-tools playwright-core@1.57.0
target/widget-tools/node_modules/.bin/playwright-core install webkit
PLAYWRIGHT_CORE="$PWD/target/widget-tools/node_modules/playwright-core" node panes-leptos/tests/browser.mjs target/leptos-web
bash panes-leptos/tests/dependencies.sh
```

## Coverage

Each [catalog entry](examples/gallery/controls.rs) uses the public `Control`
component. Numbers map to the displayed gallery key and the `control(id)`
locator in [the WebKit suite](tests/browser.mjs). Every entry has a visibility
and accessible name check. [The Rust contract test](tests/contracts.rs)
compares every part's intent to the shared model. Additional browser checks
are listed below.

| Key | Widget constructor | Browser coverage |
| ---: | --- | --- |
| 01 | `label` | Catalog |
| 02 | `button` | Catalog |
| 03 | `icon_button` | Catalog |
| 04 | `editor` | Text composition and caret in the board |
| 05 | `checkbox` | Touch, keyboard and remount |
| 06 | `toggle` | Catalog |
| 07 | `choices` select | Catalog |
| 08 | `tooltip` | Catalog |
| 09 | `choices` sidebar | Catalog |
| 10 | `choices` tabs | Roving focus and manual activation |
| 11 | `dialog` and `Modal` | Focus containment and restoration |
| 12 | `toast` | Catalog |
| 13 | `badge` | Catalog |
| 14 | `loading` | Catalog |
| 15 | `empty` | Catalog |
| 16 | `table` | Sort, filter, insert, full-width key |
| 17 | `tree` | Branch navigation, selection and named disclosure |
| 18 | `details` | Catalog |
| 19 | `progress` | Catalog |
| 20 | `metric` | Linked chart inspection |
| 21 | `choices` radio | Catalog |
| 22 | `number` | Catalog |
| 23 | `editor` password | No initial value |
| 24 | `choices` combo box | Search, IME, navigation, cancellation and commit |
| 25 | `multi_select` | Catalog |
| 26 | `date_time` | Day adjustment |
| 27 | `slider` | Keyboard step |
| 28 | `editor` multiline | Catalog |
| 29 | `breadcrumbs` | Catalog |
| 30 | `menu` | Navigation, dismissal, activation and opener restoration |
| 31 | `accordion` | Catalog |
| 32 | `choices` commands | Result navigation, cancellation and commit |
| 33 | `drawer` | Catalog |
| 34 | `grid` | Paging, column resize and focus across sorting and filtering |
| 35 | `tree` with columns | Hierarchy and data column navigation |
| 36 | `log` | Catalog |
| 37 | `timeline` | Catalog |
| 38 | `pagination` | Next page |
| 39 | `FilterEditor::view` | Add, edit and apply |

Each numbered plot uses `ChartView` twice in the [gallery](examples/gallery/plots.rs).
The WebKit `charts` test inspects both surfaces using the keyboard.

| Key | Chart kind | SVG and Canvas frame indices |
| ---: | --- | --- |
| 01 | Line | 0, 1 |
| 02 | Sparkline | 2, 3 |
| 03 | Bar | 4, 5 |
| 04 | Gauge | 6, 7 |
| 05 | Area | 8, 9 |
| 06 | Stacked | 10, 11 |
| 07 | Donut | 12, 13 |
| 08 | Heatmap | 14, 15 |
| 09 | Topology | 16, 17 |
| 10 | Selector | 18, 19 |

## Browser measurements

One release run on macOS arm64, WebKit, 1120 × 800 CSS pixels at 2× density.
The test warms up each workload for 10 updates and averages 120 more, including
the click, reactive microtasks and layout read. Timing excludes display refresh.
Memory is the WASM linear memory high-water mark after updates. It includes
allocator capacity and excludes the browser's JS heap and graphics buffers.
The build script reports gzipped WASM bytes for the whole demo.

| Features | DOM elements | Grid ms | Stream ms | WASM memory bytes | Gzip bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Layout | 41 | — | — | 1,179,648 | 260,404 |
| Widgets | 531 | 0.24 | — | 7,274,496 | 575,358 |
| Charts | 592 | — | 4.42 | 10,485,760 | 393,243 |
| Both | 1,097 | 0.26 | 4.42 | 14,286,848 | 693,403 |

The 100,000-row grid renders 10 rows and 51 descendant elements per page.
The 640 × 230 plot renders 2,549 inspection targets from 65,536 samples in
four descendant elements. DOM counts and WASM capacity stayed flat between
warm-up and the end of each workload.
