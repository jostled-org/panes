use crate::Key;
use std::collections::VecDeque;

#[derive(Default)]
pub struct Toasts {
    queue: VecDeque<(Key, Box<str>)>,
    announced: bool,
}
impl Toasts {
    pub fn push(&mut self, key: Key, text: impl Into<Box<str>>) {
        self.dismiss(key);
        self.queue.push_back((key, text.into()));
    }
    pub fn current(&self) -> Option<(Key, &str)> {
        self.queue.front().map(|(key, text)| (*key, text.as_ref()))
    }
    /// Consume a live-region announcement once without taking keyboard focus.
    pub fn announce(&mut self) -> Option<&str> {
        if self.announced {
            return None;
        }
        self.announced = !self.queue.is_empty();
        self.current().map(|pair| pair.1)
    }
    pub fn dismiss(&mut self, key: Key) {
        if self.current().is_some_and(|pair| pair.0 == key) {
            self.announced = false;
        }
        self.queue.retain(|entry| entry.0 != key);
    }
}
