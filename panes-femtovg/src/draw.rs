use femtovg::{Canvas, FillRule, Path, Renderer};
use panes::Rect;

/// Shape of a panel or overlay's local drawing region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clip {
    /// Clip to the full rectangle.
    Rect,
    /// Round all four corners by the same radius in local units.
    Rounded {
        /// Limited to half the shorter side. Nonpositive or non-finite
        /// values produce square corners.
        radius: f32,
    },
}

impl Clip {
    fn path(self, rect: &Rect) -> Path {
        let mut path = Path::new();
        match self {
            Self::Rounded { radius } if radius.is_finite() && radius > 0.0 => {
                let radius = radius.min(rect.w.min(rect.h) * 0.5);
                path.rounded_rect(0.0, 0.0, rect.w, rect.h, radius);
            }
            _ => path.rect(0.0, 0.0, rect.w, rect.h),
        }
        path
    }
}

/// Draw once with local origin at the top left of `rect` under the caller's
/// transform. The path clip intersects any existing scissor or path clip.
///
/// Both `Ok` and `Err` restore the saved canvas state and pass through unchanged.
/// Recorded draws remain queued. The caller owns frame submission.
///
/// Balance any saves inside `draw`. The scope does not catch panics or constrain
/// operations that bypass clipping, such as [`Canvas::clear_rect`].
pub fn with_clip<R: Renderer, T, E>(
    canvas: &mut Canvas<R>,
    rect: &Rect,
    clip: Clip,
    draw: impl FnOnce(&mut Canvas<R>) -> Result<T, E>,
) -> Result<T, E> {
    canvas.save();
    canvas.translate(rect.x, rect.y);
    canvas.clip_path(&clip.path(rect), FillRule::NonZero);
    let result = draw(canvas);
    canvas.restore();
    result
}
