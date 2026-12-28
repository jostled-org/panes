use crate::{Key, Kind, Node};
use panes::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Error,
}
pub struct Badge<'a> {
    pub tone: Tone,
    pub text: &'a str,
}
impl<'a> Badge<'a> {
    pub fn node(&self, key: Key, bounds: Rect) -> Node<'a> {
        Node::new(key, bounds, self.text, Kind::Status)
    }
}
