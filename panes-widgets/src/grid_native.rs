use crate::{GridFrame, GridTile, TerminalStyle};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Modifier,
    widgets::{Clear, Paragraph, Widget},
};

struct TerminalGrid<'a> {
    frame: &'a GridFrame,
    style: TerminalStyle,
}
impl GridFrame {
    /// Use the same absolute integral bounds for layout, rendering and input.
    pub fn terminal(&self, style: TerminalStyle) -> impl Widget + '_ {
        TerminalGrid { frame: self, style }
    }
}
impl Widget for TerminalGrid<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        let clip = area
            .intersection(buffer.area)
            .intersection(crate::terminal::quantize(self.frame.bounds));
        Clear.render(clip, buffer);
        buffer.set_style(clip, self.style.base);
        for tile in self.frame.tiles() {
            let bounds = crate::terminal::quantize(tile.item.bounds).intersection(clip);
            if bounds.is_empty() {
                continue;
            }
            Paragraph::new(tile.label.text.as_ref())
                .style(self.style.grid_style(tile))
                .render(bounds, buffer);
        }
    }
}
impl TerminalStyle {
    fn grid_style(&self, tile: &GridTile) -> ratatui::style::Style {
        let style = match (tile.focused, tile.selected, tile.cell()) {
            (true, ..) => self.base.patch(self.focused),
            (_, true, _) => self.base.patch(self.selected),
            (_, _, None) => self.base.add_modifier(Modifier::BOLD),
            _ => self.base,
        };
        self.tinted(style, tile.label.tone)
    }
}
