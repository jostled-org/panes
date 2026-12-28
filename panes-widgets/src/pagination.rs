use crate::ControlError;
use std::ops::Range;

pub struct Pagination {
    total: usize,
    size: usize,
    index: usize,
}
impl Pagination {
    pub fn new(total: usize, size: usize) -> Result<Self, ControlError> {
        if size == 0 {
            return Err(ControlError::EmptyCapacity);
        }
        Ok(Self {
            total,
            size,
            index: 0,
        })
    }
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn pages(&self) -> usize {
        self.total.div_ceil(self.size)
    }
    pub fn range(&self) -> Range<usize> {
        let start = self.index * self.size;
        start..start.saturating_add(self.size).min(self.total)
    }
    pub fn update(&mut self, total: usize) {
        self.total = total;
        self.index = self.index.min(self.pages().saturating_sub(1));
    }
    pub fn resize(&mut self, size: usize) -> Result<(), ControlError> {
        if size == 0 {
            return Err(ControlError::EmptyCapacity);
        }
        self.index = self.range().start / size;
        self.size = size;
        Ok(())
    }
    pub fn go_to(&mut self, index: usize) -> bool {
        if index >= self.pages() || index == self.index {
            return false;
        }
        self.index = index;
        true
    }
    pub fn advance(&mut self) -> bool {
        self.go_to(self.index + 1)
    }
    pub fn previous(&mut self) -> bool {
        self.go_to(self.index.saturating_sub(1))
    }
}
