use crate::{ControlError, Key, window};
use std::collections::VecDeque;

/// A bounded ring. Recycle evicted buffers so steady-length updates allocate nothing.
pub struct LogViewer {
    capacity: usize,
    lines: VecDeque<(Key, String)>,
    next: Key,
    anchor: Option<Key>,
    selection: Option<Key>,
}
impl LogViewer {
    pub fn new(capacity: usize) -> Result<Self, ControlError> {
        if capacity == 0 {
            return Err(ControlError::EmptyCapacity);
        }
        Ok(Self {
            capacity,
            lines: VecDeque::new(),
            next: 0,
            anchor: None,
            selection: None,
        })
    }
    pub fn push(&mut self, text: &str) -> Key {
        let mut buffer = match self.lines.len() == self.capacity {
            true => self.recycle(),
            false => String::new(),
        };
        buffer.push_str(text);
        let key = self.next;
        self.next = self.next.wrapping_add(1);
        self.lines.push_back((key, buffer));
        key
    }
    fn recycle(&mut self) -> String {
        let (key, mut buffer) = match self.lines.pop_front() {
            Some(pair) => pair,
            None => return String::new(),
        };
        if self.selection == Some(key) {
            self.selection = None;
        }
        if self.anchor == Some(key) {
            self.anchor = Some(key.wrapping_add(1));
        }
        buffer.clear();
        buffer
    }
    pub fn selected(&self) -> Option<Key> {
        self.selection
    }
    pub fn select(&mut self, key: Key) -> bool {
        if !self.lines.iter().any(|line| line.0 == key) {
            return false;
        }
        self.selection = Some(key);
        true
    }
    pub fn pause(&mut self, first: usize) {
        self.anchor = self
            .lines
            .get(first)
            .or_else(|| self.lines.back())
            .map(|line| line.0)
            .or(Some(self.next));
    }
    pub fn resume(&mut self) {
        self.anchor = None;
    }
    pub fn following(&self) -> bool {
        self.anchor.is_none()
    }
    pub fn search<'a>(&'a self, query: &'a str) -> impl Iterator<Item = (Key, &'a str)> {
        self.lines
            .iter()
            .filter(move |line| line.1.contains(query))
            .map(|(key, text)| (*key, text.as_str()))
    }
    pub fn window(&self, rows: usize) -> impl DoubleEndedIterator<Item = (Key, &str)> {
        let first = match (self.anchor, self.lines.front()) {
            (Some(anchor), Some((key, _))) => anchor.wrapping_sub(*key) as usize,
            _ => self.lines.len().saturating_sub(rows),
        };
        self.lines
            .range(window(self.lines.len(), first, rows))
            .map(|(key, text)| (*key, text.as_str()))
    }
}
