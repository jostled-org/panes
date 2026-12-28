use crate::{ControlError, Key, Node, Overlay};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

/// Deliver a completed click, tap or key press once. Ignore synthesized duplicates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Pointer(f32, f32),
    Touch(f32, f32),
    Focus(Key),
    Next,
    Previous,
    Move(Direction),
    Activate,
    Repeat,
    Escape,
    Blur,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub before: Option<Key>,
    pub after: Option<Key>,
    pub activated: Option<Key>,
    pub dismissed: Option<Key>,
}
impl Change {
    pub fn invalidates(self, key: Key) -> bool {
        self.activated == Some(key)
            || self.dismissed == Some(key)
            || (self.before != self.after && (self.before == Some(key) || self.after == Some(key)))
    }
}

#[derive(Default)]
pub struct Focus {
    current: Option<Key>,
    layers: Vec<(Overlay, Option<Key>)>,
}

impl Focus {
    pub fn current(&self) -> Option<Key> {
        self.current
    }
    pub fn top(&self) -> Option<Overlay> {
        self.layers.last().map(|entry| entry.0)
    }

    /// Update hit testing after layout without changing stacking or the saved opener.
    pub fn reposition(&mut self, key: Key, bounds: panes::Rect) -> bool {
        match self.layers.iter_mut().find(|entry| entry.0.key == key) {
            Some((overlay, _)) => {
                overlay.bounds = bounds;
                true
            }
            None => false,
        }
    }

    fn available(&self, node: &Node<'_>) -> bool {
        if !node.focusable() {
            return false;
        }
        for (overlay, _) in self.layers.iter().rev() {
            if node.layer == Some(overlay.key) || overlay.modal {
                return node.layer == Some(overlay.key);
            }
        }
        node.layer.is_none()
    }

    fn target(&self, nodes: &[Node<'_>], key: Key) -> bool {
        nodes
            .iter()
            .any(|node| node.key == key && self.available(node))
    }

    pub fn open(&mut self, overlay: Overlay, nodes: &[Node<'_>]) -> Result<Change, ControlError> {
        self.open_from(overlay, nodes, self.current)
    }

    pub(crate) fn open_from(
        &mut self,
        overlay: Overlay,
        nodes: &[Node<'_>],
        opener: Option<Key>,
    ) -> Result<Change, ControlError> {
        if self.layers.iter().any(|entry| entry.0.key == overlay.key) {
            return Err(ControlError::DuplicateOverlay);
        }
        let first = nodes
            .iter()
            .find(|n| n.layer == Some(overlay.key) && n.focusable())
            .map(|n| n.key);
        if overlay.modal && first.is_none() {
            return Err(ControlError::NoFocusTarget);
        }
        let before = self.current;
        self.layers.push((overlay, opener));
        self.current = first.or(before);
        Ok(Change {
            before,
            after: self.current,
            ..Change::default()
        })
    }

    pub fn dismiss(&mut self, nodes: &[Node<'_>]) -> Change {
        let before = self.current;
        let dismissed = self.layers.pop().map(|(layer, opener)| {
            self.current = opener
                .filter(|&key| self.target(nodes, key))
                .or_else(|| nodes.iter().find(|n| self.available(n)).map(|n| n.key));
            layer.key
        });
        Change {
            before,
            after: self.current,
            dismissed,
            activated: None,
        }
    }

    fn cycle(&self, nodes: &[Node<'_>], backward: bool) -> Option<Key> {
        let mut choices = nodes.iter().filter(|n| self.available(n)).map(|n| n.key);
        match backward {
            true => adjacent(choices.by_ref().rev(), self.current),
            false => adjacent(choices, self.current),
        }
    }

    fn spatial(&self, nodes: &[Node<'_>], direction: Direction) -> Option<Key> {
        let origin = nodes.iter().find(|n| Some(n.key) == self.current);
        let start = match origin {
            Some(node) => node.bounds.center(),
            None => return self.cycle(nodes, false),
        };
        nodes
            .iter()
            .filter(|n| self.available(n))
            .filter_map(|n| distance(start, n.bounds.center(), direction).map(|d| (d, n.key)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|pair| pair.1)
            .or(self.current)
    }

    fn hit(&self, nodes: &[Node<'_>], pointer_x: f32, y: f32) -> Option<Key> {
        let layer = self
            .layers
            .iter()
            .rev()
            .find(|(overlay, _)| overlay.bounds.contains(pointer_x, y))
            .map(|entry| entry.0.key);
        nodes
            .iter()
            .rev()
            .find(|n| n.layer == layer && n.bounds.contains(pointer_x, y) && !n.kind_is_passive())
            .filter(|n| self.available(n))
            .map(|n| n.key)
    }

    fn should_dismiss(&self, input: Input) -> bool {
        match input {
            Input::Escape => self.top().is_some(),
            Input::Pointer(x, y) | Input::Touch(x, y) => self
                .top()
                .is_some_and(|o| o.dismiss_outside && !o.bounds.contains(x, y)),
            _ => false,
        }
    }

    /// Pass current nodes in reading order, back to front. Removed keys lose focus.
    pub fn route(&mut self, nodes: &[Node<'_>], input: Input) -> Change {
        if self.should_dismiss(input) {
            return self.dismiss(nodes);
        }
        let before = self.current;
        self.current = self.current.filter(|&key| self.target(nodes, key));
        let press = match input {
            Input::Pointer(x, y) | Input::Touch(x, y) => self.hit(nodes, x, y),
            Input::Activate => self.current,
            _ => None,
        };
        self.current = match input {
            Input::Blur => None,
            Input::Focus(key) if self.target(nodes, key) => Some(key),
            Input::Next | Input::Previous => self.cycle(nodes, input == Input::Previous),
            Input::Move(direction) => self.spatial(nodes, direction),
            _ => press.or(self.current),
        };
        let activated = press.filter(|&key| {
            nodes
                .iter()
                .any(|n| n.key == key && !n.actions().is_empty())
        });
        Change {
            before,
            after: self.current,
            activated,
            dismissed: None,
        }
    }
}

pub(crate) fn adjacent(mut keys: impl Iterator<Item = Key>, current: Option<Key>) -> Option<Key> {
    let first = keys.next()?;
    if Some(first) == current {
        return keys.next().or(Some(first));
    }
    keys.find(|&key| Some(key) == current)
        .and_then(|_| keys.next())
        .or(Some(first))
}

pub(crate) fn distance(
    (x, y): (f32, f32),
    (tx, ty): (f32, f32),
    direction: Direction,
) -> Option<f32> {
    let (dx, dy) = (tx - x, ty - y);
    let (forward, side) = match direction {
        Direction::Right => (dx, dy),
        Direction::Left => (-dx, dy),
        Direction::Up => (-dy, dx),
        Direction::Down => (dy, dx),
    };
    (forward > 0.).then_some(forward + side.abs() * 2.)
}
