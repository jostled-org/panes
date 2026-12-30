use crate::{CellKey, GridFrame, Input, Key, Motion, VirtualGrid};

/// A host routes each event to the instance with the matching key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridEvent {
    pub key: Key,
    pub action: GridAction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridAction {
    Navigate(Motion),
    Scroll { rows: isize, columns: isize },
    Activate(CellKey),
}

impl GridFrame {
    pub fn event(&self, action: GridAction) -> GridEvent {
        GridEvent {
            key: self.key,
            action,
        }
    }
    /// Route completed events to the snapshot the user actually saw.
    pub fn input(&self, input: Input) -> Option<GridEvent> {
        let action = match input {
            Input::Pointer(x, y) | Input::Touch(x, y) => GridAction::Activate(self.cell_at(x, y)?),
            Input::Move(direction) => GridAction::Navigate(Motion::Step(direction)),
            Input::Activate => GridAction::Activate(self.active?),
            _ => return None,
        };
        Some(self.event(action))
    }
}

impl VirtualGrid {
    /// Apply a routed event. Only a still-visible activation returns a pair.
    /// A click focuses the cell. The host decides whether to select it.
    pub fn apply(&mut self, action: GridAction) -> Option<CellKey> {
        match action {
            GridAction::Navigate(motion) => {
                self.navigate(motion);
            }
            GridAction::Scroll { rows, columns } => self.scroll_by(rows, columns),
            GridAction::Activate(key) if self.is_visible(key) => {
                self.set_focus(Some(key)).ok()?;
                return Some(key);
            }
            GridAction::Activate(_) => {}
        }
        None
    }
}
