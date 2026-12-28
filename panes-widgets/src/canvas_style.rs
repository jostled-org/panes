use crate::{Fit, Input, Intent, Kind, Widget};
use panes::Rect;

/// How the active part of a focused widget is highlighted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusStyle {
    #[default]
    Ring,
    /// Use the accent surface with contrasting text and marks.
    Fill,
}

/// Native widget dimensions in logical canvas units. Use the same style for input and drawing.
#[derive(Clone, Copy)]
pub struct CanvasStyle {
    pub focus: FocusStyle,
    /// Base font size before applying the typeface scale.
    pub text_size: f32,
    /// Size of a choice row's trailing value before applying the typeface scale.
    pub value_size: f32,
    pub radius: f32,
    pub ring_width: f32,
    /// Space outside the surface and focus ring.
    pub outer_gutter: f32,
    /// Horizontal space around the label and between the image and text.
    pub label_gutter: f32,
    /// Height of a checkbox, switch or radio button.
    pub icon_size: f32,
    /// Maximum side of the square reserved for a row image.
    pub image_size: f32,
    pub image_fit: Fit,
}

impl Default for CanvasStyle {
    fn default() -> Self {
        Self {
            focus: FocusStyle::Ring,
            text_size: 15.,
            value_size: 15.,
            radius: 6.,
            ring_width: 2.,
            outer_gutter: 1.,
            label_gutter: 6.,
            icon_size: 16.,
            image_size: 32.,
            image_fit: Fit::Contain,
        }
    }
}

impl CanvasStyle {
    /// Route pointer and touch events using the same track as the painted slider.
    /// Images and labels share the full row target.
    pub fn input(&self, widget: &Widget, area: Rect, input: Input) -> Option<Intent> {
        match input {
            Input::Touch(x, y) | Input::Pointer(x, y)
                if widget.kind == Kind::Slider && area.contains(x, y) =>
            {
                let style = self.normalized();
                let focused = widget.focused && widget.cursor() == Some(0);
                let track = style.track(style.body(area, focused)?);
                widget.slider_model()?.drag(track, x).map(Intent::Set)
            }
            _ => widget.input(area, input),
        }
    }

    pub(crate) fn normalized(&self) -> Self {
        let size = |value: f32| match value.is_finite() {
            true => value.max(0.),
            false => 0.,
        };
        Self {
            text_size: size(self.text_size),
            value_size: size(self.value_size),
            radius: size(self.radius),
            ring_width: size(self.ring_width),
            outer_gutter: size(self.outer_gutter),
            label_gutter: size(self.label_gutter),
            icon_size: size(self.icon_size),
            image_size: size(self.image_size),
            ..*self
        }
    }

    pub(crate) fn body(&self, bounds: Rect, focused: bool) -> Option<Rect> {
        let padding = match (focused, self.focus) {
            (true, FocusStyle::Ring) => self.outer_gutter + self.ring_width * 2.,
            _ => self.outer_gutter,
        };
        let area = inset(bounds, padding);
        (area.w > 0. && area.h > 0.).then_some(area)
    }

    pub(crate) fn track(&self, area: Rect) -> Rect {
        Rect {
            x: area.x + self.label_gutter + 2.,
            y: area.center().1 - 3.,
            w: (area.w * 0.65 - self.label_gutter * 2.).max(0.),
            h: 6.,
        }
    }
}

pub(crate) fn inset(area: Rect, pad: f32) -> Rect {
    Rect {
        x: area.x + pad,
        y: area.y + pad,
        w: (area.w - 2. * pad).max(0.),
        h: (area.h - 2. * pad).max(0.),
    }
}
