use crate::{ControlError, Direction, Key, Row, window};
use std::collections::BTreeMap;

/// A keyed row index. Only the visible slice is visited during scrolling.
pub struct Grid<'a> {
    rows: Vec<Row<'a>>,
    positions: BTreeMap<Key, usize>,
    widths: Box<[f32]>,
    first: usize,
    capacity: usize,
    cursor: Option<Key>,
    column: usize,
    selected: Option<Key>,
}
impl<'a> Grid<'a> {
    pub fn new(rows: &[Row<'a>], widths: &[f32]) -> Result<Self, ControlError> {
        if widths.is_empty() || widths.iter().any(|w| !w.is_finite() || *w <= 0.) {
            return Err(ControlError::InvalidColumn);
        }
        let mut grid = Self {
            rows: Vec::new(),
            positions: BTreeMap::new(),
            widths: widths.into(),
            first: 0,
            capacity: 0,
            cursor: None,
            column: 0,
            selected: None,
        };
        grid.refresh(rows)?;
        Ok(grid)
    }
    pub fn refresh(&mut self, rows: &[Row<'a>]) -> Result<(), ControlError> {
        let positions: BTreeMap<_, _> = rows.iter().enumerate().map(|(i, r)| (r.key, i)).collect();
        if positions.len() != rows.len() {
            return Err(ControlError::DuplicateKey);
        }
        let reveal = self.window().iter().any(|r| Some(r.key) == self.cursor);
        let anchor = self
            .rows
            .get(self.first)
            .and_then(|r| positions.get(&r.key));
        if let Some(&index) = anchor {
            self.first = index;
        }
        self.first = window(rows.len(), self.first, self.capacity).start;
        self.rows.clear();
        self.rows.extend_from_slice(rows);
        self.positions = positions;
        self.selected = self.selected.filter(|key| self.positions.contains_key(key));
        self.cursor = self.cursor.filter(|key| self.positions.contains_key(key));
        if let Some(key) = self.cursor.filter(|_| reveal) {
            self.focus(key);
        }
        Ok(())
    }
    pub fn scroll(&mut self, first: usize, height: f32, row_height: f32) {
        self.capacity = match row_height > 0. && height.is_finite() {
            true => (height / row_height).ceil() as usize,
            false => 0,
        };
        self.first = window(self.rows.len(), first, self.capacity).start;
    }
    pub fn window(&self) -> &[Row<'a>] {
        &self.rows[window(self.rows.len(), self.first, self.capacity)]
    }
    pub fn first_row(&self) -> usize {
        self.first
    }
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }
    pub fn widths(&self) -> &[f32] {
        &self.widths
    }
    pub fn resize_column(&mut self, column: usize, width: f32) -> Result<(), ControlError> {
        if !width.is_finite() || width <= 0. {
            return Err(ControlError::InvalidColumn);
        }
        *self
            .widths
            .get_mut(column)
            .ok_or(ControlError::InvalidColumn)? = width;
        Ok(())
    }
    pub fn selected(&self) -> Option<Key> {
        self.selected
    }
    pub fn select(&mut self, key: Key) -> bool {
        if !self.positions.contains_key(&key) {
            return false;
        }
        self.selected = Some(key);
        true
    }
    pub fn focused(&self) -> Option<Key> {
        self.cursor
    }
    pub fn focused_cell(&self) -> Option<(Key, usize)> {
        self.cursor.map(|key| (key, self.column))
    }
    pub fn focus(&mut self, key: Key) -> bool {
        let index = match self.positions.get(&key) {
            Some(&i) => i,
            None => return false,
        };
        self.cursor = Some(key);
        let earliest = index.saturating_sub(self.capacity.saturating_sub(1));
        self.first = self.first.clamp(earliest, index);
        true
    }
    pub fn navigate(&mut self, direction: Direction) -> Option<Key> {
        let current = self.cursor.and_then(|key| self.positions.get(&key));
        let next = match (current, direction) {
            (None, _) => self.first,
            (Some(i), Direction::Up) => i.saturating_sub(1),
            (Some(i), Direction::Down) => (i + 1).min(self.rows.len() - 1),
            (Some(i), Direction::Left) => {
                self.column = self.column.saturating_sub(1);
                *i
            }
            (Some(i), Direction::Right) => {
                self.column = (self.column + 1).min(self.widths.len() - 1);
                *i
            }
        };
        let key = self.rows.get(next)?.key;
        self.focus(key);
        Some(key)
    }
}

impl Grid<'_> {
    /// Scroll by rows or resize in logical units. Never transfer keyboard focus on scroll.
    pub fn apply(&mut self, intent: crate::Intent) -> Result<(), ControlError> {
        match intent {
            crate::Intent::Navigate { from, motion } => self.move_cursor(from, motion),
            crate::Intent::Scroll(delta) => {
                self.first = window(
                    self.rows.len(),
                    self.first.saturating_add_signed(delta),
                    self.capacity,
                )
                .start;
                Ok(())
            }
            crate::Intent::ResizeColumn(index, delta) => {
                let width = self.widths.get(index).ok_or(ControlError::InvalidColumn)?;
                self.resize_column(index, *width + delta as f32)
            }
            crate::Intent::Choose(key) if self.select(key) => Ok(()),
            _ => Err(ControlError::InvalidValue),
        }
    }
}
impl crate::Widget {
    /// Place alongside a virtualized grid so scrolling never changes the focused cell.
    pub fn grid_controls(key: Key, name: &str, grid: &Grid<'_>) -> Self {
        use crate::{Intent, Kind, Part};
        let mut view = Self::new(key, name, Kind::Group);
        view.push([
            Part::button("Previous row", Intent::Scroll(-1)).disabled(grid.first == 0),
            Part::button("Next row", Intent::Scroll(1))
                .disabled(grid.first + grid.window().len() >= grid.row_count()),
        ]);
        for (index, width) in grid.widths.iter().enumerate() {
            view.push([-10, 10].map(|step| {
                let verb = match step < 0 {
                    true => "Narrow",
                    false => "Widen",
                };
                Part::button(
                    format!("{verb} column {}", index + 1),
                    Intent::ResizeColumn(index, step),
                )
                .disabled(*width + step as f32 <= 0.)
            }));
        }
        view
    }
}

impl Grid<'_> {
    fn move_cursor(
        &mut self,
        from: Option<(Key, usize)>,
        motion: crate::Motion,
    ) -> Result<(), ControlError> {
        use crate::Motion;
        let (key, column) = from
            .or(self.focused_cell())
            .or_else(|| self.window().first().map(|r| (r.key, 0)))
            .ok_or(ControlError::InvalidValue)?;
        let index = *self.positions.get(&key).ok_or(ControlError::InvalidValue)?;
        if column >= self.widths.len() {
            return Err(ControlError::InvalidColumn);
        }
        if index < self.first || index >= self.first + self.window().len() {
            return Err(ControlError::InvalidValue);
        }
        self.column = column;
        self.cursor = Some(key);
        let last = self.rows.len() - 1;
        let end = self.widths.len() - 1;
        let (next, col) = match motion {
            Motion::Step(direction) => {
                return self
                    .navigate(direction)
                    .map(drop)
                    .ok_or(ControlError::InvalidValue);
            }
            Motion::Home => (index, 0),
            Motion::End => (index, end),
            Motion::First => (0, 0),
            Motion::Last => (last, end),
            Motion::PageDown => (index.saturating_add(self.capacity).min(last), column),
            Motion::PageUp => (index.saturating_sub(self.capacity), column),
        };
        self.column = col;
        self.focus(self.rows[next].key);
        Ok(())
    }
}
