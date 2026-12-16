# panes-femtovg

Draw a `panes` layout on an existing FemtoVG canvas. The adapter borrows
the resolved rectangles and scopes the origin and clip for each draw.
Your application creates the canvas, chooses styles, handles input and
submits the frame.

## Run the example

From the workspace root, render two panels and a rounded card across their
shared edge. The example writes a 128 × 96 color image to standard output.

```sh
cargo run --locked -p panes-femtovg --example panels > panels.ppm
```

Open `panels.ppm` in a PPM viewer. The [scene](https://github.com/jostled-org/panes/blob/main/panes-femtovg/examples/panels/scene.rs)
accepts any `Canvas<R>`. The [example application](https://github.com/jostled-org/panes/blob/main/panes-femtovg/examples/panels/main.rs)
owns the offscreen target and reads back the pixels. Only the example and
drawing tests enable wgpu. They require a Vulkan, Metal or DirectX 12
adapter. Mesa's software Vulkan driver works on headless Linux.

## Draw a frame

Use FemtoVG 0.29.1 or a compatible 0.29 release. Supply viewport dimensions
in canvas units. If the viewport starts away from the origin, translate
the canvas once before drawing the frame.

```rust
use femtovg::{Canvas, Color, Paint, Path, Renderer};
use panes::{PaneError, runtime::LayoutRuntime};
use panes_femtovg::{Clip, resolve, with_clip};

fn draw<R: Renderer>(
    canvas: &mut Canvas<R>,
    runtime: &mut LayoutRuntime,
    width: f32,
    height: f32,
) -> Result<(), PaneError> {
    let frame = resolve(runtime, width, height)?;
    for panel in frame.panels() {
        with_clip(canvas, panel.rect, Clip::Rect, |local| {
            let mut path = Path::new();
            path.rect(0.0, 0.0, panel.rect.w, panel.rect.h);
            local.fill_path(&path, &Paint::color(Color::rgb(24, 46, 78)));
            Ok::<_, PaneError>(())
        })?;
    }
    for overlay in frame.overlays() {
        let clip = Clip::Rounded { radius: 8.0 };
        with_clip(canvas, overlay.rect, clip, |local| {
            let mut path = Path::new();
            path.rect(0.0, 0.0, overlay.rect.w, overlay.rect.h);
            local.fill_path(&path, &Paint::color(Color::rgb(255, 192, 72)));
            Ok::<_, PaneError>(())
        })?;
    }
    Ok(())
}
```

`frame.get(id)` looks up a panel. Panels iterate in kind groups and overlays
iterate back to front. Inspect `frame.overlay_failures()` for omitted
anchors. Runtime frames expose `diff()` and `inner()`. Both return `None`
on frames from `resolve_layout(&layout, width, height)`.

## Callback contract

- Local (0, 0) maps to the top left of the rectangle under the current
  transform. The path clip intersects the caller's scissor and path clips.
- A rounded radius is capped at half the shorter side. Nonpositive and
  non-finite radii give square corners.
- The helper calls the callback once. It restores the transform and clip
  before returning the original value or error. Draws already recorded
  remain queued even if the callback returns an error.
- Balance saves and restores within the callback. The helper does not
  catch panics. Use a filled path for a clipped background because
  FemtoVG's `clear_rect` bypasses clipping.
