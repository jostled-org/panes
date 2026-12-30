use crate::{GRID_VIEWPORT_STYLE, GridFrame, GridTile, html::escape};
use std::fmt::Write;

impl GridFrame {
    /// Panel-local fragment for both panes_css::render_html and panes_wasm::render_html.
    pub fn html(&self) -> String {
        let mut output = format!(
            r#"<div role="grid" tabindex="0" data-virtual-grid="{}" aria-label="{}" aria-rowcount="{}" aria-colcount="{}" style="{GRID_VIEWPORT_STYLE}""#,
            self.key,
            escape(&self.name),
            self.row_count,
            self.column_count
        );
        if let Some(id) = self.active_id() {
            write!(output, r#" aria-activedescendant="{id}""#).ok();
        }
        output.push('>');
        for line in &self.lines {
            write!(output, r#"<div role="row" aria-rowindex="{}">"#, line.index).ok();
            line.tiles
                .iter()
                .for_each(|tile| self.element(tile, &mut output));
            output.push_str("</div>");
        }
        output.push_str("</div>");
        output
    }
    fn element(&self, tile: &GridTile, output: &mut String) {
        write!(
            output,
            r#"<div role="{}" aria-colindex="{}" aria-label="{}" style="{}""#,
            tile.item.hit.role(),
            self.column_index(tile),
            escape(tile.label.name()),
            self.tile_style(tile)
        )
        .ok();
        if let Some(key) = tile.cell() {
            write!(
                output,
                r#" id="{}" data-row="{}" data-column="{}" aria-selected="{}""#,
                key.element_id(self.key),
                key.row,
                key.column,
                tile.selected
            )
            .ok();
        }
        write!(output, ">{}</div>", escape(&tile.label.text)).ok();
    }
}
