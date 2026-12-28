use crate::{ControlError, Direction, Key, Order, Row};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub struct Branch<'a> {
    pub row: Row<'a>,
    pub parent: Option<Key>,
}
impl<'a> Branch<'a> {
    pub const fn new(key: Key, parent: Option<Key>, cells: &'a [&'a str]) -> Self {
        Self {
            row: Row::new(key, cells),
            parent,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TreeRow<'a> {
    pub row: Row<'a>,
    pub depth: usize,
}

type Children<'a> = BTreeMap<Option<Key>, Vec<Row<'a>>>;

/// One column gives a tree view. More columns give a tree grid with sibling sorting.
#[derive(Default)]
pub struct Tree<'a> {
    children: Children<'a>,
    parents: BTreeMap<Key, Option<Key>>,
    expanded: BTreeSet<Key>,
    visible: Vec<TreeRow<'a>>,
    cursor: Option<Key>,
    selected: Option<Key>,
    order: Option<(usize, Order)>,
    grid: bool,
    column: usize,
}

impl<'a> Tree<'a> {
    pub fn new(nodes: &[Branch<'a>]) -> Result<Self, ControlError> {
        let mut tree = Self::default();
        tree.refresh(nodes)?;
        Ok(tree)
    }
    pub fn refresh(&mut self, nodes: &[Branch<'a>]) -> Result<(), ControlError> {
        let mut parents = BTreeMap::new();
        let mut children = Children::new();
        for branch in nodes {
            if parents.insert(branch.row.key, branch.parent).is_some() {
                return Err(ControlError::DuplicateKey);
            }
            children.entry(branch.parent).or_default().push(branch.row);
        }
        if traversal(&children, |_| true).len() != nodes.len() {
            return Err(ControlError::InvalidParent);
        }
        self.expanded
            .retain(|&key| children.contains_key(&Some(key)));
        self.selected = self.selected.filter(|key| parents.contains_key(key));
        self.parents = parents;
        self.children = children;
        self.grid = nodes.iter().any(|node| node.row.cells.len() > 1);
        self.order_children();
        self.rebuild();
        Ok(())
    }
    pub fn visible(&self) -> &[TreeRow<'a>] {
        &self.visible
    }
    pub fn focused(&self) -> Option<Key> {
        self.cursor
    }
    pub fn selected(&self) -> Option<Key> {
        self.selected
    }
    pub fn expanded(&self, key: Key) -> bool {
        self.expanded.contains(&key)
    }
    pub fn has_children(&self, key: Key) -> bool {
        self.children.contains_key(&Some(key))
    }
    pub fn select(&mut self, key: Key) -> bool {
        if !self.focus(key) {
            return false;
        }
        self.selected = Some(key);
        true
    }
    pub fn focus(&mut self, key: Key) -> bool {
        if !self.visible.iter().any(|n| n.row.key == key) {
            return false;
        }
        self.cursor = Some(key);
        self.column = self.column.min(self.last_column());
        true
    }
    pub fn toggle(&mut self, key: Key) -> bool {
        if !self.children.contains_key(&Some(key)) {
            return false;
        }
        if !self.expanded.remove(&key) {
            self.expanded.insert(key);
        }
        self.rebuild();
        self.expanded(key)
    }
    pub fn sort(&mut self, column: usize, order: Order) -> Result<(), ControlError> {
        if !self
            .children
            .values()
            .flatten()
            .any(|row| row.cells.len() > column)
        {
            return Err(ControlError::InvalidColumn);
        }
        self.order = Some((column, order));
        self.order_children();
        self.rebuild();
        Ok(())
    }
    fn order_children(&mut self) {
        if let Some((column, order)) = self.order {
            for rows in self.children.values_mut() {
                rows.sort_by(|a, b| order.compare(column, *a, *b));
            }
        }
    }
    fn rebuild(&mut self) {
        self.visible = traversal(&self.children, |key| self.expanded(key));
        let mut candidate = self.cursor;
        while let Some(key) = candidate {
            if self.focus(key) {
                return;
            }
            candidate = self.parents.get(&key).copied().flatten();
        }
        self.cursor = self.visible.first().map(|n| n.row.key);
        self.column = self.column.min(self.last_column());
    }
    pub fn navigate(&mut self, direction: Direction) -> Option<Key> {
        let key = self.cursor?;
        let index = self.visible.iter().position(|n| n.row.key == key)?;
        let next = match direction {
            Direction::Left if !self.expanded(key) => self.parents.get(&key).copied().flatten(),
            Direction::Right if self.expanded(key) => {
                self.children.get(&Some(key))?.first().map(|n| n.key)
            }
            Direction::Left | Direction::Right => {
                self.toggle(key);
                Some(key)
            }
            Direction::Up => self.visible.get(index.saturating_sub(1)).map(|n| n.row.key),
            Direction::Down => self.visible.get(index + 1).map(|n| n.row.key),
        };
        self.cursor = next.or(Some(key));
        self.column = self.column.min(self.last_column());
        self.cursor
    }
}

fn traversal<'a>(children: &Children<'a>, expanded: impl Fn(Key) -> bool) -> Vec<TreeRow<'a>> {
    let mut stack = Vec::new();
    let mut result = Vec::new();
    stack.extend(
        children
            .get(&None)
            .into_iter()
            .flatten()
            .rev()
            .map(|&row| TreeRow { row, depth: 0 }),
    );
    while let Some(node) = stack.pop() {
        result.push(node);
        if !expanded(node.row.key) {
            continue;
        }
        let level = children.get(&Some(node.row.key)).into_iter().flatten();
        stack.extend(level.rev().map(|&row| TreeRow {
            row,
            depth: node.depth + 1,
        }));
    }
    result
}

impl Tree<'_> {
    pub fn is_grid(&self) -> bool {
        self.grid
    }
    pub fn column(&self) -> usize {
        self.column
    }
    fn last_column(&self) -> usize {
        match self.visible.iter().find(|r| Some(r.row.key) == self.cursor) {
            Some(node) => node.row.cells.len().saturating_sub(1),
            None => 0,
        }
    }
    pub fn apply(&mut self, intent: crate::Intent) -> Result<(), ControlError> {
        use crate::Intent;
        match intent {
            Intent::Choose(key) if self.select(key) => Ok(()),
            Intent::Expand(key) if self.has_children(key) && self.focus(key) => {
                self.column = 0;
                self.toggle(key);
                Ok(())
            }
            Intent::Navigate { from, motion } => self.move_cursor(from, motion),
            _ => Err(ControlError::InvalidValue),
        }
    }
    fn move_cursor(
        &mut self,
        from: Option<(Key, usize)>,
        motion: crate::Motion,
    ) -> Result<(), ControlError> {
        use crate::Motion;
        if let Some((key, column)) = from {
            self.focus_cell(key, column)?
        }
        let key = self.cursor.ok_or(ControlError::InvalidValue)?;
        match motion {
            Motion::Step(Direction::Left) if self.column > 0 => self.column -= 1,
            Motion::Step(Direction::Right)
                if self.grid
                    && (self.column > 0 || self.expanded(key) || !self.has_children(key)) =>
            {
                self.column = (self.column + 1).min(self.last_column())
            }
            Motion::Step(direction) => {
                self.navigate(direction);
            }
            Motion::Home if self.grid => self.column = 0,
            Motion::End if self.grid => self.column = self.last_column(),
            Motion::First | Motion::Home => {
                let row = self.visible.first().ok_or(ControlError::InvalidValue)?;
                self.focus_cell(row.row.key, 0)?;
            }
            Motion::Last | Motion::End => {
                let row = self.visible.last().ok_or(ControlError::InvalidValue)?.row;
                self.focus_cell(row.key, row.cells.len().saturating_sub(1))?;
            }
            _ => return Err(ControlError::InvalidValue),
        }
        Ok(())
    }
    fn focus_cell(&mut self, key: Key, column: usize) -> Result<(), ControlError> {
        let row = self
            .visible
            .iter()
            .find(|r| r.row.key == key)
            .ok_or(ControlError::InvalidValue)?;
        if column >= row.row.cells.len().max(1) {
            return Err(ControlError::InvalidColumn);
        }
        self.cursor = Some(key);
        self.column = column;
        Ok(())
    }
}
