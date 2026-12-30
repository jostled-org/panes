use crate::{CellKey, Key, VirtualGrid};
use panes::Rect;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GridHit {
    RowHeader(Key),
    ColumnHeader(Key),
    Cell(CellKey),
}
impl GridHit {
    pub fn cell(self) -> Option<CellKey> {
        match self {
            Self::Cell(key) => Some(key),
            Self::RowHeader(_) | Self::ColumnHeader(_) => None,
        }
    }
}

/// Absolute clipped bounds and zero-based display indices. A pinned axis has no index.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridItem {
    pub hit: GridHit,
    pub bounds: Rect,
    pub row: Option<usize>,
    pub column: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct GridView<'a> {
    pub(crate) grid: &'a VirtualGrid,
}

fn rect(horizontal: (f32, f32), vertical: (f32, f32)) -> Rect {
    Rect {
        x: horizontal.0,
        y: vertical.0,
        w: horizontal.1,
        h: vertical.1,
    }
}

impl GridView<'_> {
    pub fn row_count(self) -> usize {
        self.grid.rows.len()
    }
    pub fn column_count(self) -> usize {
        self.grid.columns.len()
    }
    pub fn visible_rows(self) -> Range<usize> {
        self.grid.rows.visible()
    }
    pub fn visible_columns(self) -> Range<usize> {
        self.grid.columns.visible()
    }
    pub fn body(self) -> Rect {
        rect(self.grid.columns.track.span(), self.grid.rows.track.span())
    }
    pub(crate) fn row_header(self, row: usize) -> Option<GridItem> {
        let bounds = rect(self.grid.columns.track.strip(), self.grid.rows.slot(row));
        let hit = GridHit::RowHeader(self.grid.rows.key(row)?);
        (bounds.w > 0. && bounds.h > 0.).then_some(GridItem {
            hit,
            bounds,
            row: Some(row),
            column: None,
        })
    }
    pub fn row_headers(self) -> impl Iterator<Item = GridItem> {
        self.visible_rows()
            .filter_map(move |row| self.row_header(row))
    }
    pub fn column_headers(self) -> impl Iterator<Item = GridItem> {
        self.visible_columns().filter_map(move |column| {
            let bounds = rect(self.grid.columns.slot(column), self.grid.rows.track.strip());
            let hit = GridHit::ColumnHeader(self.grid.columns.key(column)?);
            (bounds.w > 0. && bounds.h > 0.).then_some(GridItem {
                hit,
                bounds,
                row: None,
                column: Some(column),
            })
        })
    }
    pub(crate) fn row_cells(self, row: usize) -> impl Iterator<Item = GridItem> {
        let y = self.grid.rows.slot(row);
        self.visible_columns().filter_map(move |column| {
            let bounds = rect(self.grid.columns.slot(column), y);
            let hit = GridHit::Cell(self.grid.cell(row, column)?);
            (bounds.w > 0. && bounds.h > 0.).then_some(GridItem {
                hit,
                bounds,
                row: Some(row),
                column: Some(column),
            })
        })
    }
    pub fn cells(self) -> impl Iterator<Item = GridItem> {
        self.visible_rows().flat_map(move |row| self.row_cells(row))
    }
    pub fn items(self) -> impl Iterator<Item = GridItem> {
        self.column_headers()
            .chain(self.row_headers())
            .chain(self.cells())
    }
    pub fn hit(self, pointer_x: f32, pointer_y: f32) -> Option<GridHit> {
        if !self.grid.layout().bounds.contains(pointer_x, pointer_y) {
            return None;
        }
        let rows = &self.grid.rows;
        let columns = &self.grid.columns;
        match (
            pointer_x < columns.track.start,
            pointer_y < rows.track.start,
        ) {
            (true, true) => None,
            (true, false) => rows.hit(pointer_y).map(GridHit::RowHeader),
            (false, true) => columns.hit(pointer_x).map(GridHit::ColumnHeader),
            (false, false) => Some(GridHit::Cell(CellKey {
                row: rows.hit(pointer_y)?,
                column: columns.hit(pointer_x)?,
            })),
        }
    }
}
