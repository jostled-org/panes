use crate::{Direction, Intent, Key, Widget, focus::adjacent};

/// Navigation requests are independent of key codes and platform focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Step(Direction),
    Home,
    End,
    First,
    Last,
    PageUp,
    PageDown,
}

/// The interaction pattern of a control, independent of its visual marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Composite {
    Tabs,
    Tree,
    TreeGrid,
    Grid,
    Menu,
    ComboBox { open: bool },
    Commands { open: bool },
}

impl Widget {
    pub fn composite(&self) -> Option<Composite> {
        self.composite
    }
    /// Activate the focused part. On a tree grid the first column controls the branch.
    pub fn activate_cursor(&self) -> Option<Intent> {
        let intent = self.action(self.cursor()?)?;
        match (self.composite, intent, self.active_cell()) {
            (Some(Composite::TreeGrid), Intent::Choose(key), Some((_, 0)))
                if self
                    .parts()
                    .any(|p| self.intent(p) == Some(Intent::Expand(key))) =>
            {
                Some(Intent::Expand(key))
            }
            (Some(Composite::ComboBox { .. } | Composite::Commands { .. }), _, None) => None,
            _ => Some(intent),
        }
    }
    /// Data columns exclude disclosure buttons. A scrolled-out grid cursor has no visible cell.
    pub fn active_cell(&self) -> Option<(Key, usize)> {
        let mut cursor = self.cursor?;
        for row in self.rows() {
            if cursor >= row.len() {
                cursor -= row.len();
                continue;
            }
            let key = match row[cursor].intent? {
                Intent::Choose(key) => key,
                _ => return None,
            };
            let column = match self.composite {
                Some(Composite::TreeGrid) => cursor.saturating_sub(1),
                Some(Composite::Grid) => cursor,
                _ => 0,
            };
            return Some((key, column));
        }
        None
    }
    /// A menu's transient highlight does not change the application selection.
    pub fn menu_step(&self, from: Option<Key>, motion: Motion) -> Option<Key> {
        if self.composite != Some(Composite::Menu) || !self.enabled() {
            return None;
        }
        let mut keys = self
            .rows()
            .filter_map(|row| match self.intent(row.first()?) {
                Some(Intent::Choose(key)) => Some(key),
                _ => None,
            });
        match motion {
            Motion::Home => keys.next(),
            Motion::End => keys.next_back(),
            Motion::Step(Direction::Down) => adjacent(keys, from),
            Motion::Step(Direction::Up) => adjacent(keys.rev(), from),
            _ => None,
        }
    }
}

impl Composite {
    pub fn popup_open(self) -> bool {
        matches!(
            self,
            Self::ComboBox { open: true } | Self::Commands { open: true } | Self::Menu
        )
    }
    /// Motions that make sense for this pattern. Editors keep caret movement.
    pub fn accepts(self, motion: Motion) -> bool {
        use Direction::{Down, Left, Right, Up};
        use Motion::{End, First, Home, Last, Step};
        match self {
            Self::Grid => true,
            Self::TreeGrid => matches!(motion, Step(_) | First | Last | Home | End),
            Self::Tree => matches!(motion, Step(_) | Home | End),
            Self::ComboBox { .. } | Self::Commands { .. } => matches!(motion, Step(Up | Down)),
            Self::Tabs => matches!(motion, Step(Left | Right) | Home | End),
            Self::Menu => matches!(motion, Step(Up | Down) | Home | End),
        }
    }
}
