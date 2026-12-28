use panes::Rect;

#[derive(Debug, Clone, Copy)]
pub enum Fit {
    /// Show the entire image, leaving unused space on either side if necessary.
    Contain,
    /// Fill the destination. Clip any overflow to its edges.
    Cover,
}

impl Fit {
    /// Center the scaled image in the destination. Empty dimensions return an empty rectangle.
    pub fn bounds(self, area: Rect, (width, height): (usize, usize)) -> Rect {
        if width == 0 || height == 0 || area.w <= 0. || area.h <= 0. {
            return Rect::default();
        }
        let (x, y) = (area.w / width as f32, area.h / height as f32);
        let scale = match self {
            Self::Contain => x.min(y),
            Self::Cover => x.max(y),
        };
        let (w, h) = (width as f32 * scale, height as f32 * scale);
        Rect {
            x: area.center().0 - w / 2.,
            y: area.center().1 - h / 2.,
            w,
            h,
        }
    }
}
