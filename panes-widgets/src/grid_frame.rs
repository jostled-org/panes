use crate::{CellKey, GridHit, GridItem, GridView, Key, Tone, grid_axis::Track};
use panes::Rect;

/// Host presentation for a visible cell or header. An absent label paints an empty cell.
#[derive(Debug, PartialEq, Eq)]
pub struct GridLabel {
    pub text: Box<str>,
    pub accessible_name: Option<Box<str>>,
    pub tone: Tone,
}
impl GridLabel {
    pub fn new(text: impl Into<Box<str>>) -> Self {
        Self {
            text: text.into(),
            accessible_name: None,
            tone: Tone::Neutral,
        }
    }
    pub fn name(&self) -> &str {
        match &self.accessible_name {
            Some(name) => name,
            None => &self.text,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct GridTile {
    pub item: GridItem,
    pub label: GridLabel,
    pub focused: bool,
    pub selected: bool,
}
impl GridTile {
    pub fn cell(&self) -> Option<CellKey> {
        self.item.hit.cell()
    }
}

/// A pinned column-header line has no row key. Indices include the header tracks
/// and start at one for accessibility bridges.
#[derive(Debug, PartialEq)]
pub struct GridLine {
    pub key: Option<Key>,
    pub index: usize,
    pub tiles: Box<[GridTile]>,
}

/// Owned visible output for renderers that need a snapshot. Use a unique instance key per pane.
#[derive(Debug, PartialEq)]
pub struct GridFrame {
    vertical: Track,
    horizontal: Track,
    pub key: Key,
    pub name: Box<str>,
    pub bounds: Rect,
    pub active: Option<CellKey>,
    pub row_count: usize,
    pub column_count: usize,
    pub row_headers: bool,
    pub lines: Box<[GridLine]>,
}
impl GridFrame {
    /// Resolve against the original display order, even after the model changes.
    pub fn cell_at(&self, x: f32, y: f32) -> Option<CellKey> {
        let row = self.vertical.offset(y)?;
        let column = self.horizontal.offset(x)?;
        let headers = usize::from(self.lines.first()?.key.is_none());
        let line = self.lines.get(row.checked_add(headers)?)?;
        let left = usize::from(line.tiles.first()?.item.column.is_none());
        let tile = line.tiles.get(column.checked_add(left)?)?;
        tile.cell()
    }

    pub fn tiles(&self) -> impl Iterator<Item = &GridTile> {
        self.lines.iter().flat_map(|line| line.tiles.iter())
    }
}
impl GridView<'_> {
    fn tile(self, item: GridItem, label: Option<GridLabel>) -> GridTile {
        let cell = item.hit.cell();
        GridTile {
            item,
            label: match label {
                Some(value) => value,
                None => GridLabel::new(""),
            },
            focused: cell.is_some() && cell == self.grid.focused(),
            selected: cell.is_some() && cell == self.grid.selected(),
        }
    }
    /// Look up each visible item once. No text is requested for offscreen slots.
    pub fn frame(
        self,
        key: Key,
        name: impl Into<Box<str>>,
        mut label: impl FnMut(GridHit) -> Option<GridLabel>,
    ) -> GridFrame {
        let layout = self.grid.layout();
        let row_headers = layout.row_header_width > 0.;
        let offset = usize::from(layout.column_header_height > 0.);
        let mut paint = |item: GridItem| self.tile(item, label(item.hit));
        let mut lines = Vec::new();
        let headers: Box<[_]> = self.column_headers().map(&mut paint).collect();
        if !headers.is_empty() {
            lines.push(GridLine {
                key: None,
                index: 1,
                tiles: headers,
            });
        }
        for row in self.visible_rows() {
            let tiles: Box<[_]> = self
                .row_header(row)
                .into_iter()
                .chain(self.row_cells(row))
                .map(&mut paint)
                .collect();
            if !tiles.is_empty() {
                lines.push(GridLine {
                    key: self.grid.rows.key(row),
                    index: row + 1 + offset,
                    tiles,
                });
            }
        }
        GridFrame {
            vertical: self.grid.rows.track,
            horizontal: self.grid.columns.track,
            key,
            name: name.into(),
            bounds: layout.bounds,
            active: self.grid.activate(),
            row_count: self.row_count() + offset,
            column_count: self.column_count() + usize::from(row_headers),
            row_headers,
            lines: lines.into_boxed_slice(),
        }
    }
}
