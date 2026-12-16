use femtovg::{Canvas, Color, Paint, Path, Renderer};
use panes::{Layout, Overlay, PaneError, Rect};
use panes_femtovg::{Clip, resolve, with_clip};

/// Draw two adjacent panels, then a floating card across their shared edge.
pub fn draw<R: Renderer>(canvas: &mut Canvas<R>) -> Result<(), PaneError> {
    let mut runtime = Layout::split("left", "right").into_runtime()?;
    runtime.add_overlay("card", Overlay::center().fixed(48.0, 32.0))?;
    let frame = resolve(&mut runtime, canvas.width() as f32, canvas.height() as f32)?;

    for panel in frame.panels() {
        let color = match panel.kind {
            "left" => Color::rgb(24, 46, 78),
            _ => Color::rgb(24, 126, 132),
        };
        paint_region(canvas, panel.rect, Clip::Rect, color)?;
    }
    for overlay in frame.overlays() {
        paint_region(
            canvas,
            overlay.rect,
            Clip::Rounded { radius: 8.0 },
            Color::rgb(255, 192, 72),
        )?;
    }
    Ok(())
}

fn paint_region<R: Renderer>(
    canvas: &mut Canvas<R>,
    rect: &Rect,
    clip: Clip,
    color: Color,
) -> Result<(), PaneError> {
    with_clip(canvas, rect, clip, |local| {
        let mut background = Path::new();
        background.rect(0.0, 0.0, rect.w, rect.h);
        local.fill_path(&background, &Paint::color(color));
        Ok(())
    })
}
