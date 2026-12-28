use crate::{ControlError, Direction, Key, Kind, Node, State, Tone};
use panes::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item<'a> {
    pub key: Key,
    pub name: &'a str,
    /// Supplementary text on the same focus target as the name.
    pub value: Option<&'a str>,
    pub tone: Tone,
    pub enabled: bool,
}
impl<'a> Item<'a> {
    pub const fn new(key: Key, name: &'a str) -> Self {
        Self {
            key,
            name,
            value: None,
            tone: Tone::Neutral,
            enabled: true,
        }
    }
    pub const fn with_value(mut self, value: &'a str) -> Self {
        self.value = Some(value);
        self
    }
    pub const fn with_tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn node(self, bounds: Rect, kind: Kind) -> Node<'a> {
        let state = match self.enabled {
            true => State::Ready,
            false => State::Disabled,
        };
        let mut node = Node::new(self.key, bounds, self.name, kind).state(state);
        node.tone = self.tone;
        match self.value {
            Some(value) => node.with_value(value),
            None => node,
        }
    }
}
pub(crate) fn unique(keys: impl IntoIterator<Item = Key>) -> Result<(), ControlError> {
    let mut seen = std::collections::BTreeSet::new();
    if keys.into_iter().any(|key| !seen.insert(key)) {
        return Err(ControlError::DuplicateKey);
    }
    Ok(())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceMode {
    Select,
    ComboBox,
    Commands,
    Radio,
    Tabs,
    Sidebar,
}

impl ChoiceMode {
    fn persistent(self) -> bool {
        matches!(self, Self::Radio | Self::Tabs | Self::Sidebar)
    }
    fn kind(self) -> Kind {
        match self {
            Self::Commands => Kind::MenuItem,
            Self::Radio => Kind::Radio,
            Self::Tabs => Kind::Tab,
            Self::Sidebar => Kind::Link,
            _ => Kind::Option,
        }
    }
}

/// Cursor and draft search belong to the interaction. Only a commit changes the stored key.
pub struct Choices<'a> {
    mode: ChoiceMode,
    items: &'a [Item<'a>],
    selected: Option<Key>,
    cursor: Option<Key>,
    open: bool,
    query: String,
}

impl<'a> Choices<'a> {
    pub fn mode(&self) -> ChoiceMode {
        self.mode
    }
    pub fn new(
        mode: ChoiceMode,
        items: &'a [Item<'a>],
        selected: Option<Key>,
    ) -> Result<Self, ControlError> {
        let mut list = Self {
            mode,
            items: &[],
            selected,
            cursor: selected,
            open: mode.persistent(),
            query: String::new(),
        };
        list.refresh(items)?;
        Ok(list)
    }
    pub fn refresh(&mut self, items: &'a [Item<'a>]) -> Result<(), ControlError> {
        unique(items.iter().map(|item| item.key))?;
        self.items = items;
        self.selected = self.selected.filter(|&key| {
            self.mode != ChoiceMode::Commands && items.iter().any(|i| i.key == key && i.enabled)
        });
        if self.mode == ChoiceMode::Radio && self.selected.is_none() {
            self.selected = self.first();
        }
        self.cursor = self
            .cursor
            .filter(|&key| self.enabled(key))
            .or_else(|| self.first());
        Ok(())
    }
    pub fn selected(&self) -> Option<Key> {
        self.selected
    }
    pub fn cursor(&self) -> Option<Key> {
        self.cursor
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn display(&self) -> &str {
        if self.open && matches!(self.mode, ChoiceMode::Commands | ChoiceMode::ComboBox) {
            return &self.query;
        }
        match self.items.iter().find(|i| Some(i.key) == self.selected) {
            Some(i) => i.name,
            None => "",
        }
    }
    pub fn node(&self, key: Key, bounds: Rect) -> Option<Node<'a>> {
        self.matches().find(|item| item.key == key).map(|item| {
            item.node(bounds, self.mode.kind())
                .selected(self.selected == Some(key))
        })
    }
    /// Collapse the sidebar to icons below twelve ems.
    pub fn collapsed(&self, width: f32, scale: f32) -> bool {
        self.mode == ChoiceMode::Sidebar && width < 192. * scale
    }
    pub fn matches(&self) -> impl DoubleEndedIterator<Item = Item<'a>> + '_ {
        let query = self.query.to_lowercase();
        self.items
            .iter()
            .copied()
            .filter(move |item| query.is_empty() || item.name.to_lowercase().contains(&query))
    }
    fn first(&self) -> Option<Key> {
        self.matches().find(|i| i.enabled).map(|i| i.key)
    }
    fn enabled(&self, key: Key) -> bool {
        self.matches().any(|i| i.enabled && i.key == key)
    }
    pub fn open(&mut self) {
        self.open = true;
        self.cursor = self.selected.or_else(|| self.first());
    }
    pub fn search(&mut self, text: &str) {
        self.open = true;
        self.query.clear();
        self.query.push_str(text);
        self.cursor = self.first();
    }
    pub fn step(&mut self, direction: Direction) -> Option<Key> {
        if !self.open {
            self.open();
        }
        let backward = matches!(direction, Direction::Up | Direction::Left);
        self.cursor = self.next_key(backward);
        if self.mode == ChoiceMode::Radio {
            self.selected = self.cursor;
        }
        self.cursor
    }
    fn next_key(&self, backward: bool) -> Option<Key> {
        let keys = self.matches().filter(|i| i.enabled).map(|i| i.key);
        match backward {
            true => crate::focus::adjacent(keys.rev(), self.cursor),
            false => crate::focus::adjacent(keys, self.cursor),
        }
    }
    pub fn choose(&mut self, key: Key) -> Option<Key> {
        if !self.open || !self.enabled(key) {
            return None;
        }
        self.selected = (self.mode != ChoiceMode::Commands).then_some(key);
        self.cancel();
        Some(key)
    }
    pub fn commit(&mut self) -> Option<Key> {
        self.choose(self.cursor?)
    }
    pub fn cancel(&mut self) {
        self.query.clear();
        self.cursor = self.selected;
        self.open = self.mode.persistent();
    }
}

impl Choices<'_> {
    /// Apply an editor draft or a composite action. Only choosing commits a result.
    pub fn apply(&mut self, intent: crate::Intent, text: &str) -> Result<(), ControlError> {
        use crate::Intent;
        match intent {
            Intent::Edit => self.search(text),
            Intent::Open if !self.open => self.open(),
            Intent::Open | Intent::Dismiss => self.cancel(),
            Intent::Choose(key) => {
                self.choose(key).ok_or(ControlError::InvalidValue)?;
            }
            Intent::Navigate { from, motion } => self.move_cursor(from.map(|p| p.0), motion)?,
            _ => return Err(ControlError::InvalidValue),
        }
        Ok(())
    }
    fn move_cursor(
        &mut self,
        from: Option<Key>,
        motion: crate::Motion,
    ) -> Result<(), ControlError> {
        use crate::Motion;
        match from {
            Some(key) if !self.enabled(key) => return Err(ControlError::InvalidValue),
            Some(key) => self.cursor = Some(key),
            None => (),
        }
        let closed = !self.open;
        match motion {
            Motion::Step(Direction::Down) if closed => self.open(),
            Motion::Step(Direction::Up) if closed => {
                self.open();
                self.cursor = self.last_enabled();
            }
            Motion::Step(direction) => {
                self.step(direction);
            }
            Motion::Home => self.cursor = self.first(),
            Motion::End => self.cursor = self.last_enabled(),
            _ => return Err(ControlError::InvalidValue),
        }
        Ok(())
    }
    fn last_enabled(&self) -> Option<Key> {
        self.matches().rev().find(|i| i.enabled).map(|i| i.key)
    }
}
