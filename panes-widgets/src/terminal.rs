use crate::fitting::{fit_infallible, value_width};
use crate::{Alignment, Checkbox, Mark, Part, TerminalStyle, Widget};
use panes::PanelId;
use panes_ratatui::TerminalFrame;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment as Align, Rect},
    style::Style,
    widgets::{Clear, Paragraph, Widget as Draw, Wrap},
};

/// Draw with the default ANSI colors. Use [TerminalStyle::render] for a themed frame.
pub fn render_terminal<'a>(
    frame: &TerminalFrame<'_>,
    buffer: &mut Buffer,
    lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
) {
    TerminalStyle::default().render(frame, buffer, lookup);
}

impl TerminalStyle {
    /// Draw every mapped panel with this style, leaving unmapped panels untouched.
    pub fn render<'a>(
        &self,
        frame: &TerminalFrame<'_>,
        buffer: &mut Buffer,
        mut lookup: impl FnMut(PanelId) -> Option<&'a Widget>,
    ) {
        for panel in frame.panels() {
            if let Some(view) = lookup(panel.id) {
                self.widget(view).render(panel.rect, buffer);
            }
        }
    }

    /// Borrow a widget for a single Ratatui `Frame::render_widget` call.
    pub fn widget<'a>(&'a self, view: &'a Widget) -> impl Draw + 'a {
        StyledWidget { style: self, view }
    }
}

struct StyledWidget<'a> {
    style: &'a TerminalStyle,
    view: &'a Widget,
}

fn logical(area: Rect) -> panes::Rect {
    panes::Rect {
        x: area.x.into(),
        y: area.y.into(),
        w: area.width.into(),
        h: area.height.into(),
    }
}
impl Widget {
    /// Terminal events use absolute cell coordinates, including the buffer origin.
    pub fn terminal_input(&self, area: Rect, input: crate::Input) -> Option<crate::Intent> {
        let area = logical(area);
        let (column, row) = match input {
            crate::Input::Touch(x, y) | crate::Input::Pointer(x, y) => (x, y),
            _ => return self.input(area, input),
        };
        let (rect, part) = self
            .layout(area)
            .map(|(bounds, part)| (logical(quantize(bounds)), part))
            .find(|(bounds, _)| bounds.contains(column, row))?;
        match self.intent(part)? {
            crate::Intent::Set(_) => {
                let track = panes::Rect {
                    w: (rect.w - part.text.len() as f32 - 2.).max(0.),
                    ..rect
                };
                self.slider_model()?
                    .drag(track, column)
                    .map(crate::Intent::Set)
            }
            intent => Some(intent),
        }
    }
}
pub(crate) fn quantize(area: panes::Rect) -> Rect {
    let left = area.x.round() as u16;
    let top = area.y.round() as u16;
    Rect::new(
        left,
        top,
        ((area.x + area.w).round() as u16).saturating_sub(left),
        ((area.y + area.h).round() as u16).saturating_sub(top),
    )
}

impl Draw for &Widget {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        TerminalStyle::default().widget(self).render(area, buffer);
    }
}

impl Draw for StyledWidget<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let clip = area.intersection(buffer.area);
        Clear.render(clip, buffer);
        if self.view.lines.is_empty() {
            buffer.set_style(clip, self.style.base);
            return;
        }
        let cursor = self.view.cursor();
        for (index, (bounds, part)) in self.view.layout(logical(area)).enumerate() {
            let rect = quantize(bounds).intersection(clip);
            let focused = self.view.focused && cursor == Some(index);
            let style = self.style.part(self.view.state, part, focused);
            paint(buffer, rect, part, style);
        }
    }
}
fn paint(buffer: &mut Buffer, rect: Rect, part: &Part, style: Style) {
    if rect.is_empty() {
        return;
    }
    let align = match part.mark {
        Mark::Text(Alignment::End) => Align::Right,
        Mark::Text(Alignment::Center) | Mark::Button | Mark::Icon | Mark::Tab => Align::Center,
        _ => Align::Left,
    };
    let text = display(part, usize::from(rect.width));
    if let Some(value) = part.value.as_deref().filter(|s| !s.is_empty()) {
        return pair(buffer, rect, &text, value, style);
    }
    let mut paragraph = Paragraph::new(text).style(style).alignment(align);
    if matches!(part.mark, Mark::Multiline | Mark::Text(_)) {
        paragraph = paragraph.wrap(Wrap { trim: false });
    }
    paragraph.render(rect, buffer);
}
fn columns(s: &str) -> f32 {
    ratatui::text::Span::raw(s).width() as f32
}
fn fit_columns(text: &str, limit: f32) -> std::borrow::Cow<'_, str> {
    match limit {
        1. if columns(text) > 1. => std::borrow::Cow::Borrowed("…"),
        _ => fit_infallible(text, limit, columns),
    }
}
fn pair(buffer: &mut Buffer, rect: Rect, name: &str, value: &str, style: Style) {
    if style.bg.is_some() {
        buffer.set_style(rect, style);
    }
    let available = f32::from(rect.width.saturating_sub(1));
    let width = value_width(available, columns(name), columns(value)).ceil();
    let left = fit_columns(name, available - width);
    let right = fit_columns(value, width);
    let x = rect.right().saturating_sub(columns(&right) as u16);
    buffer.set_string(rect.x, rect.y, left, style);
    buffer.set_string(x, rect.y, right, style);
}
fn display(part: &Part, width: usize) -> String {
    let text = &part.text;
    match part.mark {
        Mark::Check(Checkbox::Mixed) => format!("[-] {text}"),
        Mark::Check(Checkbox::Checked) => format!("[x] {text}"),
        Mark::Check(Checkbox::Unchecked) => format!("[ ] {text}"),
        Mark::Radio(true) => format!("(*) {text}"),
        Mark::Radio(false) => format!("( ) {text}"),
        Mark::Switch(true) => format!("[ ON] {text}"),
        Mark::Switch(false) => format!("[OFF] {text}"),
        Mark::Disclosure(true) => format!("{}▾ {text}", " ".repeat(part.depth.min(width))),
        Mark::Disclosure(false) => format!("{}▸ {text}", " ".repeat(part.depth.min(width))),
        Mark::Button | Mark::Icon => format!("[ {text} ]"),
        Mark::Badge => format!("◆ {text}"),
        Mark::Field | Mark::Password | Mark::Number | Mark::Date => format!("│ {text}"),
        Mark::Slider(..) | Mark::Progress(Some(_)) => bar(part, width),
        Mark::Loading(phase) => {
            format!("{} {text}", ["◐", "◓", "◑", "◒"][(phase * 4.) as usize % 4])
        }
        Mark::Progress(None) => format!("… {text}"),
        Mark::Tab if part.selected => format!("▸ {text}"),
        _ => text.to_string(),
    }
}
fn bar(part: &Part, width: usize) -> String {
    let space = width.saturating_sub(part.text.len() + 2);
    let fraction = match part.fraction() {
        Some(f) => f,
        None => return part.text.to_string(),
    };
    let filled = (space as f32 * fraction).round() as usize;
    let marker = match part.mark {
        Mark::Slider(..) => "●",
        _ => "▏",
    };
    format!(
        "{}{marker}{} {}",
        "━".repeat(filled),
        "─".repeat(space.saturating_sub(filled)),
        part.text
    )
}
