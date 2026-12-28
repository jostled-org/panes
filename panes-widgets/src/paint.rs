use femtovg::{Canvas, ErrorKind, ImageId, Paint, Path, Renderer};
use palette_core::{Color, femtovg::solid_paint};
use panes::Rect;
use panes_femtovg::{Clip, with_clip};

use crate::Fit;

/// Fill a rounded rectangle in the current canvas coordinates.
pub fn surface(canvas: &mut Canvas<impl Renderer>, rect: Rect, radius: f32, paint: &Paint) {
    let mut path = Path::new();
    path.rounded_rect(rect.x, rect.y, rect.w, rect.h, radius);
    canvas.fill_path(&path, paint);
}

/// Place an image inside a rounded clip, restoring the caller's canvas state.
pub fn image(
    canvas: &mut Canvas<impl Renderer>,
    id: ImageId,
    rect: Rect,
    fit: Fit,
    radius: f32,
) -> Result<(), ErrorKind> {
    let local = Rect {
        x: 0.,
        y: 0.,
        ..rect
    };
    let area = fit.bounds(local, canvas.image_size(id)?);
    if area.w == 0. || area.h == 0. {
        return Ok(());
    }
    with_clip(canvas, &rect, Clip::Rounded { radius }, |canvas| {
        surface(
            canvas,
            area,
            0.,
            &Paint::image(id, area.x, area.y, area.w, area.h, 0., 1.),
        );
        Ok(())
    })
}

/// Draw after clipped content. Reserve twice `width` outside every edge.
pub fn focus_frame(
    canvas: &mut Canvas<impl Renderer>,
    rect: Rect,
    radius: f32,
    width: f32,
    accent: &Color,
    separator: &Color,
) {
    for (gap, color, weight) in [(width, separator, width * 2.), (width * 1.5, accent, width)] {
        let mut path = Path::new();
        path.rounded_rect(
            rect.x - gap,
            rect.y - gap,
            rect.w + gap * 2.,
            rect.h + gap * 2.,
            radius + gap,
        );
        let mut paint = solid_paint(color);
        paint.set_line_width(weight);
        canvas.stroke_path(&path, &paint);
    }
}
