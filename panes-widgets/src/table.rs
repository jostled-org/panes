use crate::decimal::Decimal;
use crate::{ControlError, Key, choices::unique};
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Row<'a> {
    pub key: Key,
    pub cells: &'a [&'a str],
}
impl<'a> Row<'a> {
    pub const fn new(key: Key, cells: &'a [&'a str]) -> Self {
        Self { key, cells }
    }
    fn matches(self, query: &str) -> bool {
        query.is_empty() || self.cells.iter().any(|s| s.to_lowercase().contains(query))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Ascending,
    Descending,
}
impl Order {
    pub(crate) fn compare(self, column: usize, left: Row<'_>, right: Row<'_>) -> Ordering {
        let order = match (left.cells.get(column), right.cells.get(column)) {
            (Some(a), Some(b)) => compare_cells(a, b),
            (a, b) => a.cmp(&b),
        };
        match self {
            Self::Ascending => order,
            Self::Descending => order.reverse(),
        }
    }
}

// A fixed category order keeps mixed columns transitive.
fn compare_cells(left: &str, right: &str) -> Ordering {
    match (Decimal::parse(left), Decimal::parse(right)) {
        (Some(a), Some(b)) => a.compare(&b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.cmp(right),
    }
}

pub struct Table<'a> {
    source: Vec<Row<'a>>,
    visible: Vec<Row<'a>>,
    query: String,
    ordering: Option<(usize, Order)>,
    selected: Option<Key>,
}
impl<'a> Table<'a> {
    pub fn new(rows: &[Row<'a>]) -> Result<Self, ControlError> {
        let mut table = Self {
            source: Vec::new(),
            visible: Vec::new(),
            query: String::new(),
            ordering: None,
            selected: None,
        };
        table.refresh(rows)?;
        Ok(table)
    }
    pub fn refresh(&mut self, rows: &[Row<'a>]) -> Result<(), ControlError> {
        unique(rows.iter().map(|row| row.key))?;
        self.source.clear();
        self.source.extend_from_slice(rows);
        self.selected = self
            .selected
            .filter(|&key| rows.iter().any(|r| r.key == key));
        self.rebuild();
        Ok(())
    }
    pub fn ordering(&self) -> Option<(usize, Order)> {
        self.ordering
    }
    pub fn rows(&self) -> &[Row<'a>] {
        &self.visible
    }
    pub fn selected(&self) -> Option<Key> {
        self.selected
    }
    /// A filter can hide the selected row while its details are still open.
    pub fn selected_row(&self) -> Option<Row<'a>> {
        let key = self.selected?;
        self.source.iter().find(|row| row.key == key).copied()
    }
    pub fn select(&mut self, key: Key) -> bool {
        if !self.visible.iter().any(|row| row.key == key) {
            return false;
        }
        self.selected = Some(key);
        true
    }
    pub fn filter(&mut self, query: &str) {
        self.query = query.to_lowercase();
        self.rebuild();
    }
    pub fn sortable(&self, column: usize) -> bool {
        self.source.iter().any(|row| row.cells.len() > column)
    }
    pub fn sort(&mut self, column: usize, order: Order) -> Result<(), ControlError> {
        if !self.sortable(column) {
            return Err(ControlError::InvalidColumn);
        }
        self.ordering = Some((column, order));
        self.rebuild();
        Ok(())
    }
    fn rebuild(&mut self) {
        self.visible.clear();
        self.visible.extend(
            self.source
                .iter()
                .copied()
                .filter(|row| row.matches(&self.query)),
        );
        if let Some((column, order)) = self.ordering {
            self.visible.sort_by(|a, b| order.compare(column, *a, *b));
        }
    }
}
