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
