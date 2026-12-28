use crate::{Key, Node, State, Tone, Typeface, focus_frame, surface};
use femtovg::{Align, Canvas, ErrorKind, Renderer};
use palette_core::{Color, femtovg::solid_paint};
use panes::Rect;
use panes_femtovg::{Clip, with_clip};

/// Semantic colors for a native host. Supply your own colors or start with a preset.
pub struct Skin {
    pub background: Color,
    pub surface: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b }
}

impl Skin {
    /// Prefer the theme's background on an accent fill, with a high-contrast fallback.
    pub fn on_accent(&self) -> Color {
        let black = rgb(0, 0, 0);
        let white = rgb(255, 255, 255);
        match self.accent.contrast_ratio(&self.background) {
            ratio if ratio >= 4.5 => self.background,
            _ if self.accent.contrast_ratio(&black) >= 4.5 => black,
            _ => white,
        }
    }

    pub fn dark() -> Self {
        Self {
            background: rgb(9, 19, 30),
            surface: rgb(28, 49, 76),
            text: rgb(239, 244, 250),
            muted: rgb(169, 186, 203),
            accent: rgb(159, 246, 206),
            success: rgb(133, 233, 149),
            warning: rgb(254, 211, 117),
            error: rgb(255, 171, 171),
        }
    }
    pub fn light() -> Self {
        Self {
            background: rgb(247, 250, 249),
            surface: rgb(220, 233, 238),
            text: rgb(24, 39, 55),
            muted: rgb(71, 90, 107),
            accent: rgb(10, 78, 65),
            success: rgb(8, 84, 57),
            warning: rgb(106, 61, 0),
            error: rgb(145, 25, 45),
        }
    }
    pub fn ink(&self, tone: Tone, state: State) -> &Color {
        match (state, tone) {
            (State::Disabled | State::Busy, _) => &self.muted,
            (State::Invalid, _) | (_, Tone::Error) => &self.error,
            (_, Tone::Neutral) => &self.text,
            (_, Tone::Accent) => &self.accent,
            (_, Tone::Success) => &self.success,
            (_, Tone::Warning) => &self.warning,
        }
    }
    /// A clipped name/value row. The supplied bounds include the outer focus gutter.
    pub fn control(
        &self,
        canvas: &mut Canvas<impl Renderer>,
        face: Typeface,
        node: Node<'_>,
        focus: Option<Key>,
        tone: Tone,
    ) -> Result<(), ErrorKind> {
        let area = Rect {
            x: node.bounds.x + 6.,
            y: node.bounds.y + 6.,
            w: node.bounds.w - 12.,
            h: node.bounds.h - 12.,
        };
        if area.w <= 0. || area.h <= 0. {
            return Ok(());
        }
        surface(canvas, area, 8., &solid_paint(&self.surface));
        let text = self.ink(tone, node.state);
        with_clip(canvas, &area, Clip::Rounded { radius: 8. }, |canvas| {
            draw_pair(canvas, face, area, node, text)
        })?;
        if focus == Some(node.key) {
            focus_frame(canvas, area, 8., 2., &self.accent, &self.background);
        }
        Ok(())
    }
}

fn draw_pair(
    canvas: &mut Canvas<impl Renderer>,
    face: Typeface,
    area: Rect,
    node: Node<'_>,
    text: &Color,
) -> Result<(), ErrorKind> {
    let mut label = Rect {
        x: 10.,
        y: 0.,
        w: (area.w - 20.).max(0.),
        h: area.h,
    };
    if let Some(value) = node.value() {
        let width = face.width(canvas, value, 16.)?.min(label.w * 0.5);
        let right = Rect {
            x: label.x + label.w - width,
            w: width,
            ..label
        };
        face.label(canvas, right, value, 16., Align::Right, text)?;
        label.w = (label.w - width - 8.).max(0.);
    }
    face.label(canvas, label, node.name, 16., Align::Left, text)?;
    Ok(())
}
