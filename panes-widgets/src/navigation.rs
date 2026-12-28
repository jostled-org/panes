use crate::{ControlError, Item, Key, choices::unique};

pub struct Breadcrumbs<'a>(&'a [Item<'a>]);
impl<'a> Breadcrumbs<'a> {
    pub fn new(path: &'a [Item<'a>]) -> Result<Self, ControlError> {
        unique(path.iter().map(|item| item.key))?;
        Ok(Self(path))
    }
    pub fn current(&self) -> Option<Item<'a>> {
        self.0.last().copied()
    }
    pub fn ancestor(&self, key: Key) -> Option<Key> {
        self.0
            .iter()
            .take(self.0.len().saturating_sub(1))
            .find(|i| i.key == key && i.enabled)
            .map(|i| i.key)
    }
    /// Return overflow menu entries and the visible suffix. Include separator space in measure.
    pub fn layout(&self, width: f32, measure: impl Fn(&str) -> f32) -> (&[Item<'a>], &[Item<'a>]) {
        let mut remaining = width;
        let mut start = self.0.len();
        for item in self.0.iter().rev() {
            remaining -= measure(item.name);
            if remaining < 0. && start < self.0.len() {
                break;
            }
            start -= 1;
        }
        (&self.0[..start], &self.0[start..])
    }
}
