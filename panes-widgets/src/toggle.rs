use crate::{Change, Key};

#[derive(Default)]
pub struct Toggle(pub bool);
impl Toggle {
    pub fn on(&self) -> bool {
        self.0
    }
    pub fn apply(&mut self, key: Key, change: Change) -> Option<bool> {
        (change.activated == Some(key)).then(|| {
            self.0 = !self.0;
            self.0
        })
    }
}
