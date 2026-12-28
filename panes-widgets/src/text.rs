use std::borrow::Cow;

use femtovg::{Align, Baseline, Canvas, ErrorKind, FontId, Paint, Renderer};
use palette_core::{Color, femtovg::solid_paint};
use panes::Rect;

use crate::fit_text_with;

/// A font registered with one canvas. Copies share the font handle.
#[derive(Clone, Copy)]
pub struct Typeface {
    font: FontId,
    scale: f32,
    weight: Option<f32>,
    tabular: bool,
}

impl Typeface {
    pub(crate) fn line_height(self, size: f32) -> f32 {
        (size * self.scale * 1.3).max(1.)
    }
    fn new(font: FontId, scale: f32) -> Self {
        Self {
            font,
            scale,
            weight: None,
            tabular: false,
        }
    }

    pub fn load(
        canvas: &mut Canvas<impl Renderer>,
        path: &str,
        scale: f32,
    ) -> Result<Self, ErrorKind> {
        Ok(Self::new(canvas.add_font(path)?, scale))
    }

    pub fn from_bytes(
        canvas: &mut Canvas<impl Renderer>,
        bytes: &[u8],
        scale: f32,
    ) -> Result<Self, ErrorKind> {
        Ok(Self::new(canvas.add_font_mem(bytes)?, scale))
    }

    /// Select a variable font’s OpenType `wght` axis in design units.
    #[must_use]
    pub fn with_weight(self, weight: f32) -> Self {
        Self {
            weight: Some(weight),
            ..self
        }
    }

    /// Center ASCII digits in cells as wide as the widest digit at this size.
    #[must_use]
    pub fn with_tabular_digits(self) -> Self {
        Self {
            tabular: true,
            ..self
        }
    }

    fn paint(self, size: f32, mut paint: Paint) -> Paint {
        paint.set_font(&[self.font]);
        paint.set_font_size(size * self.scale);
        paint.set_text_baseline(Baseline::Middle);
        if let Some(weight) = self.weight {
            paint.set_font_weight(weight);
        }
        paint
    }

    /// Measure an untruncated label in canvas units.
    pub fn width(
        &self,
        canvas: &Canvas<impl Renderer>,
        text: &str,
        size: f32,
    ) -> Result<f32, ErrorKind> {
        let paint = self.paint(size, Paint::default());
        let digits = self.digit_width(canvas, &paint)?;
        measure(canvas, text, &paint, digits)
    }

    fn digit_width(
        self,
        canvas: &Canvas<impl Renderer>,
        paint: &Paint,
    ) -> Result<Option<f32>, ErrorKind> {
        if !self.tabular {
            return Ok(None);
        }
        ('0'..='9')
            .try_fold(0_f32, |widest, digit| {
                let glyph = canvas.measure_text(0., 0., digit.encode_utf8(&mut [0; 4]), paint)?;
                Ok(widest.max(glyph.width()))
            })
            .map(Some)
    }

    /// Fit, align and draw a label. Returns the width of the fitted text.
    pub fn label(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        rect: Rect,
        text: &str,
        size: f32,
        align: Align,
        color: &Color,
    ) -> Result<f32, ErrorKind> {
        let mut paint = self.paint(size, solid_paint(color));
        let digits = self.digit_width(canvas, &paint)?;
        let fitted = fit_text(text, rect.w, |s| measure(canvas, s, &paint, digits))?;
        if fitted.is_empty() {
            return Ok(0.);
        }
        let fraction = match align {
            Align::Left => 0.,
            Align::Right => 1.,
            Align::Center => 0.5,
        };
        let anchor = rect.x + rect.w * fraction;
        if digits.is_none() {
            paint.set_text_align(align);
            return Ok(canvas
                .fill_text(anchor, rect.center().1, fitted, &paint)?
                .width());
        }
        let width = measure(canvas, &fitted, &paint, digits)?;
        let mut x = anchor - width * fraction;
        paint.set_text_align(Align::Center);
        for (part, fixed) in runs(&fitted, digits) {
            let advance = run_width(canvas, part, &paint, fixed)?;
            canvas.fill_text(x + advance * 0.5, rect.center().1, part, &paint)?;
            x += advance;
        }
        Ok(width)
    }
}

// Shape adjacent non-digits together so kerning and joined scripts survive.
fn runs(mut text: &str, digits: Option<f32>) -> impl Iterator<Item = (&str, Option<f32>)> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let (end, fixed) = match digits.and_then(|_| text.find(|ch: char| ch.is_ascii_digit())) {
            Some(0) => (1, digits),
            Some(index) => (index, None),
            None => (text.len(), None),
        };
        let part = &text[..end];
        text = &text[end..];
        Some((part, fixed))
    })
}

fn run_width(
    canvas: &Canvas<impl Renderer>,
    text: &str,
    paint: &Paint,
    fixed: Option<f32>,
) -> Result<f32, ErrorKind> {
    match fixed {
        Some(width) => Ok(width),
        None => Ok(canvas.measure_text(0., 0., text, paint)?.width()),
    }
}

fn measure(
    canvas: &Canvas<impl Renderer>,
    text: &str,
    paint: &Paint,
    digits: Option<f32>,
) -> Result<f32, ErrorKind> {
    runs(text, digits).try_fold(0., |width, (part, fixed)| {
        Ok(width + run_width(canvas, part, paint, fixed)?)
    })
}

/// Fit a label with a FemtoVG measurement callback.
pub fn fit_text(
    text: &str,
    width: f32,
    measure: impl Fn(&str) -> Result<f32, ErrorKind>,
) -> Result<Cow<'_, str>, ErrorKind> {
    fit_text_with(text, width, measure)
}
