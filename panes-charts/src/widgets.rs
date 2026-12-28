use crate::{Scene, Target};
use panes_widgets::{Key, Kind, Node, Widget};

impl Scene {
    /// Include this node in the host's single focus order.
    pub fn node(&self, key: Key) -> Node<'_> {
        Node::new(key, self.bounds, &self.title, Kind::Group)
            .composite()
            .with_value(&self.summary)
    }
}
impl Target {
    /// Preserve the exact description including units, freshness and threshold states.
    pub fn metric(&self, key: Key, name: &str) -> Widget {
        Widget::formatted_metric(key, name, self.description.as_ref())
    }
}
