use crate::{Mark, Part, State, Tone};
use palette_core::{Palette, ResolvedPalette};
use ratatui::style::{Color, Modifier, Style};

/// Reusable Ratatui styles for a frame or a single widget.
/// Convert a palette once when the host changes themes. The default uses ANSI colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalStyle {
    pub base: Style,
    /// Applied over the base style for selected parts without focus.
    pub selected: Style,
    /// Applied over the base style for the active part of a focused widget.
    pub focused: Style,
    pub muted: Color,
    pub accent: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
}

impl Default for TerminalStyle {
    fn default() -> Self {
        Self {
            base: Style::new().fg(Color::Reset),
            selected: Style::new()
                .fg(Color::Cyan)
                .add_modifier(Modifier::UNDERLINED),
            focused: Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD),
            muted: Color::DarkGray,
            accent: Color::Cyan,
            success: Color::Green,
            warning: Color::Yellow,
            error: Color::LightRed,
        }
    }
}

impl From<&Palette> for TerminalStyle {
    fn from(palette: &Palette) -> Self {
        Self::from(&palette.resolve())
    }
}

impl From<&ResolvedPalette> for TerminalStyle {
    fn from(palette: &ResolvedPalette) -> Self {
        // palette-core's terminal feature also enables Ratatui's default backend.
        let rgb = |c: palette_core::Color| Color::Rgb(c.r, c.g, c.b);
        Self {
            base: Style::new()
                .fg(rgb(palette.base.foreground))
                .bg(rgb(palette.base.background)),
            selected: Style::new()
                .fg(rgb(palette.typography.selection_text))
                .bg(rgb(palette.surface.selection))
                .add_modifier(Modifier::UNDERLINED),
            focused: Style::new()
                .bg(rgb(palette.surface.focus))
                .add_modifier(Modifier::BOLD),
            muted: rgb(palette.base.foreground_dark),
            accent: rgb(palette.semantic.info),
            success: rgb(palette.semantic.success),
            warning: rgb(palette.semantic.warning),
            error: rgb(palette.semantic.error),
        }
    }
}

impl TerminalStyle {
    pub(crate) fn part(&self, state: State, part: &Part, focused: bool) -> Style {
        let style = match part.mark {
            _ if focused => self.base.patch(self.focused),
            _ if part.selected => self.base.patch(self.selected),
            Mark::Heading | Mark::Badge | Mark::Metric => self.base.add_modifier(Modifier::BOLD),
            Mark::Link | Mark::Tab => self.base.add_modifier(Modifier::UNDERLINED),
            _ => self.base,
        };
        match (state, part.tone) {
            (State::Disabled | State::Busy, _) => style.fg(self.muted),
            _ if part.disabled => style.fg(self.muted),
            (State::Invalid, _) | (_, Tone::Error) => style.fg(self.error),
            (_, tone) => self.tinted(style, tone),
        }
    }

    pub(crate) fn tinted(&self, style: Style, tone: Tone) -> Style {
        match tone {
            Tone::Accent => style.fg(self.accent),
            Tone::Success => style.fg(self.success),
            Tone::Warning => style.fg(self.warning),
            Tone::Error => style.fg(self.error),
            Tone::Neutral => style,
        }
    }
}
