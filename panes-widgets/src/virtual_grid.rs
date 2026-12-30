use crate::{
    Direction, GridView, Key, Motion,
    grid_axis::{Axis, Track},
};
use panes::Rect;
use thiserror::Error;

/// Logical identity independent of display order and sparse contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellKey {
    pub row: Key,
    pub column: Key,
}

/// Host coordinates. Header extents may be zero. Cell extents must be positive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLayout {
    pub bounds: Rect,
    pub row_height: f32,
    pub column_width: f32,
    pub row_header_width: f32,
    pub column_header_height: f32,
}
impl GridLayout {
    fn tracks(self) -> Result<(Track, Track), VirtualGridError> {
        let b = self.bounds;
        Ok((
            Track::new(b.y, b.h, self.column_header_height, self.row_height, "row")?,
            Track::new(b.x, b.w, self.row_header_width, self.column_width, "column")?,
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum VirtualGridError {
    #[error("duplicate row key {0}")]
    DuplicateRow(Key),
    #[error("duplicate column key {0}")]
    DuplicateColumn(Key),
    #[error("missing row key {0}")]
    MissingRow(Key),
    #[error("missing column key {0}")]
    MissingColumn(Key),
    #[error("invalid bounds on the {0} axis")]
    InvalidBounds(&'static str),
    #[error("invalid {0} cell extent")]
    InvalidCell(&'static str),
    #[error("invalid header extent on the {0} axis")]
    InvalidHeader(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LostAxis {
    Row,
    Column,
    Both,
}

/// A refresh never silently substitutes the new occupant of a display slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use]
pub struct GridLoss {
    pub focus: Option<(CellKey, LostAxis)>,
    pub selection: Option<(CellKey, LostAxis)>,
}

/// Two keyed orders and a viewport. The host owns the actual cell data.
pub struct VirtualGrid {
    pub(crate) rows: Axis,
    pub(crate) columns: Axis,
    layout: GridLayout,
    focus: Option<CellKey>,
    selection: Option<CellKey>,
}

impl VirtualGrid {
    pub fn new(
        rows: &[Key],
        columns: &[Key],
        layout: GridLayout,
    ) -> Result<Self, VirtualGridError> {
        let (vertical, horizontal) = layout.tracks()?;
        Ok(Self {
            rows: Axis::new(rows, vertical, VirtualGridError::DuplicateRow)?,
            columns: Axis::new(columns, horizontal, VirtualGridError::DuplicateColumn)?,
            layout,
            focus: None,
            selection: None,
        })
    }
    pub fn layout(&self) -> GridLayout {
        self.layout
    }
    pub fn view(&self) -> GridView<'_> {
        GridView { grid: self }
    }
    pub fn focused(&self) -> Option<CellKey> {
        self.focus
    }
    pub fn selected(&self) -> Option<CellKey> {
        self.selection
    }
    pub fn first_cell(&self) -> Option<CellKey> {
        self.cell(self.rows.first, self.columns.first)
    }
    pub(crate) fn cell(&self, row: usize, column: usize) -> Option<CellKey> {
        Some(CellKey {
            row: self.rows.key(row)?,
            column: self.columns.key(column)?,
        })
    }
    fn position(&self, key: CellKey) -> Result<(usize, usize), VirtualGridError> {
        Ok((
            self.rows
                .position(key.row)
                .ok_or(VirtualGridError::MissingRow(key.row))?,
            self.columns
                .position(key.column)
                .ok_or(VirtualGridError::MissingColumn(key.column))?,
        ))
    }
    pub fn set_focus(&mut self, key: Option<CellKey>) -> Result<(), VirtualGridError> {
        key.map(|cell| self.position(cell)).transpose()?;
        self.focus = key;
        Ok(())
    }
    pub fn select(&mut self, key: Option<CellKey>) -> Result<(), VirtualGridError> {
        key.map(|cell| self.position(cell)).transpose()?;
        self.selection = key;
        Ok(())
    }
    pub fn scroll_to(&mut self, row: usize, column: usize) {
        self.rows.scroll(row);
        self.columns.scroll(column);
    }
    pub fn scroll_by(&mut self, rows: isize, columns: isize) {
        self.scroll_to(
            self.rows.first.saturating_add_signed(rows),
            self.columns.first.saturating_add_signed(columns),
        );
    }
    pub fn scroll_to_cell(&mut self, key: CellKey) -> Result<(), VirtualGridError> {
        let (row, column) = self.position(key)?;
        self.scroll_to(row, column);
        Ok(())
    }
    pub fn reveal(&mut self, key: CellKey) -> Result<(), VirtualGridError> {
        let (row, column) = self.position(key)?;
        self.rows.reveal(row);
        self.columns.reveal(column);
        Ok(())
    }
    pub fn is_visible(&self, key: CellKey) -> bool {
        self.position(key).is_ok_and(|(row, column)| {
            self.rows.visible().contains(&row) && self.columns.visible().contains(&column)
        })
    }
    pub fn activate(&self) -> Option<CellKey> {
        self.focus.filter(|&key| self.is_visible(key))
    }

    fn loss(&self, key: Option<CellKey>) -> Option<(CellKey, LostAxis)> {
        let key = key?;
        let axis = match (
            self.rows.position(key.row),
            self.columns.position(key.column),
        ) {
            (None, None) => LostAxis::Both,
            (None, Some(_)) => LostAxis::Row,
            (Some(_), None) => LostAxis::Column,
            (Some(_), Some(_)) => return None,
        };
        Some((key, axis))
    }
    /// Replace both orders transactionally and preserve visible focus.
    pub fn refresh(&mut self, rows: &[Key], columns: &[Key]) -> Result<GridLoss, VirtualGridError> {
        let mut next = Self::new(rows, columns, self.layout)?;
        next.rows.restore(&self.rows);
        next.columns.restore(&self.columns);
        let loss = GridLoss {
            focus: next.loss(self.focus),
            selection: next.loss(self.selection),
        };
        next.focus = self.focus.filter(|_| loss.focus.is_none());
        next.selection = self.selection.filter(|_| loss.selection.is_none());
        if let Some(key) = next.focus.filter(|_| self.activate().is_some()) {
            next.reveal(key)?;
        }
        *self = next;
        Ok(loss)
    }
    pub fn set_layout(&mut self, layout: GridLayout) -> Result<(), VirtualGridError> {
        let (vertical, horizontal) = layout.tracks()?;
        let visible = self.activate();
        self.rows.resize(vertical);
        self.columns.resize(horizontal);
        self.layout = layout;
        if let Some(key) = visible.filter(|_| self.has_cells()) {
            self.reveal(key)?;
        }
        Ok(())
    }
    fn has_cells(&self) -> bool {
        !self.rows.visible().is_empty() && !self.columns.visible().is_empty()
    }
    /// Move by display order and reveal the result. Selection is independent.
    pub fn navigate(&mut self, motion: Motion) -> Option<CellKey> {
        if !self.has_cells() {
            return None;
        }
        let (row, column) = match self.focus {
            Some(key) => self.destination(self.position(key).ok()?, motion),
            None => (self.rows.first, self.columns.first),
        };
        self.focus = self.cell(row, column);
        self.rows.reveal(row);
        self.columns.reveal(column);
        self.focus
    }
    fn destination(&self, (row, column): (usize, usize), motion: Motion) -> (usize, usize) {
        let last = self.rows.len() - 1;
        let end = self.columns.len() - 1;
        match motion {
            Motion::Step(Direction::Left) => (row, column.saturating_sub(1)),
            Motion::Step(Direction::Right) => (row, (column + 1).min(end)),
            Motion::Step(Direction::Up) => (row.saturating_sub(1), column),
            Motion::Step(Direction::Down) => ((row + 1).min(last), column),
            Motion::Home => (row, 0),
            Motion::End => (row, end),
            Motion::First => (0, 0),
            Motion::Last => (last, end),
            Motion::PageUp => (row.saturating_sub(self.rows.page()), column),
            Motion::PageDown => (row.saturating_add(self.rows.page()).min(last), column),
        }
    }
}
