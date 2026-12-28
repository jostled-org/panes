use panes::Rect;
use thiserror::Error;

/// Stable host identifier. Keep keys unique across visible layers.
pub type Key = u64;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ControlError {
    #[error("an icon button needs an accessible name")]
    MissingName,
    #[error("the overlay is already open")]
    DuplicateOverlay,
    #[error("a modal overlay needs an enabled focus target")]
    NoFocusTarget,
    #[error("keys must be unique")]
    DuplicateKey,
    #[error("the parent key is missing or forms a cycle")]
    InvalidParent,
    #[error("range bounds, step or initial value are invalid")]
    InvalidRange,
    #[error("the field is read-only")]
    ReadOnly,
    #[error("selection must be an ordered range of UTF-8 boundaries")]
    InvalidSelection,
    #[error("finish composition before committing")]
    Composing,
    #[error("the value failed validation")]
    InvalidValue,
    #[error("invalid decimal precision")]
    Precision,
    #[error("value is outside its bounds")]
    OutOfBounds,
    #[error("value is off the step interval")]
    OffStep,
    #[error("invalid date or missing UTC offset")]
    InvalidDate,
    #[error("invalid column or width")]
    InvalidColumn,
    #[error("the capacity must be positive")]
    EmptyCapacity,
    #[error("predicate type or operator is incompatible with the field")]
    InvalidPredicate,
}

/// Accessibility roles, independent of a platform's element or widget types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Label,
    Button,
    TextBox,
    Password,
    Checkbox,
    Switch,
    Select,
    Tooltip,
    Link,
    Tab,
    Dialog,
    Status,
    Progress,
    Row,
    TreeItem,
    Metric,
    Radio,
    Number,
    ComboBox,
    Option,
    DateTime,
    Slider,
    MenuItem,
    Disclosure,
    GridCell,
    Log,
    ListItem,
    Group,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Ready,
    Disabled,
    Busy,
    ReadOnly,
    Invalid,
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Activate,
    Edit,
    Toggle,
    Expand,
    Select,
    Increment,
    Decrement,
    Dismiss,
}

impl Kind {
    fn operations(self) -> &'static [Operation] {
        match self {
            Self::Button | Self::Link | Self::MenuItem => &[Operation::Activate],
            Self::TextBox | Self::Password => &[Operation::Edit],
            Self::Checkbox | Self::Switch => &[Operation::Toggle],
            Self::Select | Self::Disclosure => &[Operation::Expand],
            Self::Tab | Self::Row | Self::Radio | Self::Option | Self::GridCell => {
                &[Operation::Select]
            }
            Self::TreeItem => &[Operation::Select, Operation::Expand],
            Self::ComboBox | Self::DateTime => &[Operation::Edit, Operation::Expand],
            Self::Slider => &[Operation::Increment, Operation::Decrement],
            Self::Number => &[Operation::Edit, Operation::Increment, Operation::Decrement],
            Self::Dialog => &[Operation::Dismiss],
            _ => &[],
        }
    }
}

/// One frame's semantic and hit-test data. The host publishes focus from [crate::Focus].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node<'a> {
    pub key: Key,
    pub bounds: Rect,
    pub name: &'a str,
    pub kind: Kind,
    pub state: State,
    pub tone: crate::Tone,
    pub selected: bool,
    pub expanded: Option<bool>,
    pub layer: Option<Key>,
    value: Option<&'a str>,
    composite: bool,
}

impl<'a> Node<'a> {
    pub fn new(key: Key, bounds: Rect, name: &'a str, kind: Kind) -> Self {
        Self {
            key,
            bounds,
            name,
            kind,
            state: State::Ready,
            tone: crate::Tone::Neutral,
            selected: false,
            expanded: None,
            layer: None,
            value: None,
            composite: false,
        }
    }
    pub fn inside(mut self, key: Key) -> Self {
        self.layer = Some(key);
        self
    }
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }
    pub fn with_value(mut self, value: &'a str) -> Self {
        self.value = (self.kind != Kind::Password).then_some(value);
        self
    }
    pub fn value(&self) -> Option<&'a str> {
        self.value
    }
    pub fn actions(&self) -> &'static [Operation] {
        match self.state {
            State::Ready | State::Invalid if self.composite => &[Operation::Activate],
            State::Ready | State::Invalid => self.kind.operations(),
            _ => &[],
        }
    }
    pub(crate) fn kind_is_passive(&self) -> bool {
        !self.composite && self.kind.operations().is_empty()
    }
    pub fn composite(mut self) -> Self {
        self.composite = true;
        self
    }
    pub fn focusable(&self) -> bool {
        self.kind != Kind::Dialog
            && (!self.actions().is_empty()
                || self.state == State::ReadOnly && !self.kind.operations().is_empty())
    }
}

pub struct IconButton<'a, I> {
    pub icon: I,
    pub button: Node<'a>,
}
impl<'a, I> IconButton<'a, I> {
    pub fn new(key: Key, bounds: Rect, name: &'a str, icon: I) -> Result<Self, ControlError> {
        if name.trim().is_empty() {
            return Err(ControlError::MissingName);
        }
        Ok(Self {
            icon,
            button: Node::new(key, bounds, name, Kind::Button),
        })
    }
}
