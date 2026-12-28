use crate::Key;
pub struct EmptyState {
    pub message: &'static str,
    recovery: Option<Key>,
}
impl EmptyState {
    pub fn no_data(recovery: Option<Key>) -> Self {
        Self {
            message: "No data yet",
            recovery,
        }
    }
    pub fn no_matches(recovery: Option<Key>) -> Self {
        Self {
            message: "No matching results",
            recovery,
        }
    }
    pub fn recover(&self) -> Option<Key> {
        self.recovery
    }
}
