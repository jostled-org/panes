use femtovg::{
    Canvas, CompositeOperation, ErrorKind, ImageId, LayerEffects, Paint, Path, Renderer,
};
use palette_core::{Color, femtovg::solid_paint};
use panes::Rect;
use panes_femtovg::{Clip, with_clip};

use crate::Fit;

/// A host-owned row image. Icons use the image's alpha as coverage, regardless of RGB.
#[derive(Clone, Copy, Debug)]
pub enum RowImage {
    Original(ImageId),
    Icon(ImageId),
}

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
    paint_image(canvas, id, rect, fit, radius, None)
}

impl RowImage {
    pub(crate) fn draw(
        self,
        canvas: &mut Canvas<impl Renderer>,
        rect: Rect,
        fit: Fit,
        radius: f32,
        ink: &Color,
    ) -> Result<(), ErrorKind> {
        match self {
            Self::Original(id) => image(canvas, id, rect, fit, radius),
            Self::Icon(id) => paint_image(canvas, id, rect, fit, radius, Some(ink)),
        }
    }
}

fn paint_image(
    canvas: &mut Canvas<impl Renderer>,
    id: ImageId,
    rect: Rect,
    fit: Fit,
    radius: f32,
    ink: Option<&Color>,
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
        let paint = Paint::image(id, area.x, area.y, area.w, area.h, 0., 1.);
        match ink {
            None => surface(canvas, area, 0., &paint),
            Some(color) => icon(canvas, local, area, &paint, color)?,
        }
        Ok(())
    })
}

fn icon(
    canvas: &mut Canvas<impl Renderer>,
    local: Rect,
    area: Rect,
    paint: &Paint,
    color: &Color,
) -> Result<(), ErrorKind> {
    // Isolate SourceIn so the row background never contributes to coverage.
    canvas.intersect_scissor(0., 0., local.w, local.h);
    if !canvas.begin_layer(&LayerEffects::new()) {
        canvas.end_layer();
        return Err(ErrorKind::TransientImageBudgetExceeded);
    }
    surface(canvas, area, 0., paint);
    canvas.global_composite_operation(CompositeOperation::SourceIn);
    surface(canvas, local, 0., &solid_paint(color));
    canvas.end_layer();
    Ok(())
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
