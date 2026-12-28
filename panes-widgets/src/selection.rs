use crate::Key;
use std::collections::BTreeSet;

#[derive(Default)]
pub struct MultiSelect(BTreeSet<Key>);
impl MultiSelect {
    pub fn add(&mut self, key: Key) -> bool {
        self.0.insert(key)
    }
    pub fn remove(&mut self, key: Key) -> bool {
        self.0.remove(&key)
    }
    pub fn contains(&self, key: Key) -> bool {
        self.0.contains(&key)
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn keys(&self) -> impl Iterator<Item = Key> + '_ {
        self.0.iter().copied()
    }
}

pub struct Accordion {
    multiple: bool,
    sections: MultiSelect,
}
impl Accordion {
    pub fn new(multiple: bool) -> Self {
        Self {
            multiple,
            sections: MultiSelect::default(),
        }
    }
    pub fn expanded(&self, key: Key) -> bool {
        self.sections.contains(key)
    }
    pub fn toggle(&mut self, key: Key) -> bool {
        if self.sections.remove(key) {
            return false;
        }
        if !self.multiple {
            self.sections.clear();
        }
        self.sections.add(key)
    }
}
