use crate::{CellKey, GridFrame, GridHit, GridTile, Key, Tone};

/// Keep the DOM viewport anchored to the panel while the host replaces its visible rows.
pub const GRID_VIEWPORT_STYLE: &str =
    "position:relative;width:100%;height:100%;overflow:hidden;contain:size";

impl CellKey {
    pub fn element_id(self, instance: Key) -> String {
        format!("vg-{instance}-{}-{}", self.row, self.column)
    }
}

impl GridFrame {
    pub fn active_id(&self) -> Option<String> {
        self.active.map(|cell| cell.element_id(self.key))
    }
    pub fn column_index(&self, tile: &GridTile) -> usize {
        match tile.item.column {
            Some(index) => index + 1 + usize::from(self.row_headers),
            None => 1,
        }
    }
    /// Only validated geometry and fixed CSS tokens enter the style attribute.
    pub fn tile_style(&self, tile: &GridTile) -> String {
        let rect = tile.item.bounds;
        let left = rect.x - self.bounds.x;
        let top = rect.y - self.bounds.y;
        let fill = match (tile.selected, tile.cell()) {
            (true, _) => "var(--grid-selected,Highlight)",
            (_, None) => "var(--grid-header,transparent)",
            _ => "transparent",
        };
        let ink = match (tile.selected, tile.label.tone) {
            (true, _) => "var(--grid-selected-ink,HighlightText)",
            (_, Tone::Accent) => "var(--grid-accent,currentColor)",
            (_, Tone::Error) => "var(--grid-error,currentColor)",
            (_, Tone::Success) => "var(--grid-success,currentColor)",
            (_, Tone::Warning) => "var(--grid-warning,currentColor)",
            _ => "inherit",
        };
        let focus = match tile.focused {
            true => "outline:2px solid var(--grid-focus,currentColor);outline-offset:-2px",
            false => "",
        };
        format!(
            "position:absolute;left:{left}px;top:{top}px;width:{}px;height:{}px;box-sizing:border-box;overflow:hidden;white-space:nowrap;text-overflow:ellipsis;background:{fill};color:{ink};{focus}",
            rect.w, rect.h
        )
    }
}

impl GridHit {
    pub fn role(self) -> &'static str {
        match self {
            Self::Cell(_) => "gridcell",
            Self::RowHeader(_) => "rowheader",
            Self::ColumnHeader(_) => "columnheader",
        }
    }
}
