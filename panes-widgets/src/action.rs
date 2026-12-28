use panes::Rect;

/// Semantics for the host's accessibility tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Button,
    Label,
}

/// A host-keyed button with its full accessible label and resolved bounds.
#[derive(Clone, Copy, Debug)]
pub struct Action<'a, K> {
    pub bounds: Rect,
    pub label: &'a str,
    pub key: K,
}

impl<'a, K: Eq> Action<'a, K> {
    pub fn new(bounds: Rect, label: &'a str, key: K) -> Self {
        Self { bounds, label, key }
    }

    pub fn role(&self) -> Role {
        Role::Button
    }

    pub fn focused(&self, selection: Option<K>) -> bool {
        selection.as_ref() == Some(&self.key)
    }

    /// Call for each action touched by a change of selection.
    pub fn needs_redraw(&self, prior: Option<K>, next: Option<K>) -> bool {
        self.focused(prior) != self.focused(next)
    }

    pub fn activate(&self, selection: Option<K>) -> Option<&K> {
        self.focused(selection).then_some(&self.key)
    }
}
