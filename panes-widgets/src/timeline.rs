use crate::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warning,
    Error,
}
#[derive(Clone, Copy, Debug)]
pub struct Event<'a> {
    pub key: Key,
    pub timestamp: i64,
    pub category: &'a str,
    pub severity: Severity,
    pub details: &'a str,
}
#[derive(Default)]
pub struct Timeline<'a>(Vec<Event<'a>>);
impl<'a> Timeline<'a> {
    pub fn insert(&mut self, event: Event<'a>) {
        self.0.retain(|e| e.key != event.key);
        let index = self
            .0
            .partition_point(|e| (e.timestamp, e.key) < (event.timestamp, event.key));
        self.0.insert(index, event);
    }
    pub fn events<'s>(
        &'s self,
        category: Option<&'s str>,
        minimum: Option<Severity>,
    ) -> impl Iterator<Item = &'s Event<'a>> {
        self.0.iter().filter(move |e| {
            category.is_none_or(|c| e.category == c)
                && minimum.is_none_or(|level| e.severity >= level)
        })
    }
    pub fn inspect(&self, key: Key) -> Option<&Event<'a>> {
        self.0.iter().find(|e| e.key == key)
    }
}
