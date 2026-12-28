use crate::{Alignment, Checkbox, Intent, Scale, Tone};

/// Visual and semantic primitives shared by the output integrations.
#[derive(Debug, Clone, Copy)]
pub enum Mark {
    Text(Alignment),
    Heading,
    Button,
    Icon,
    Field,
    Password,
    Multiline,
    Number,
    Date,
    Check(Checkbox),
    Switch(bool),
    Radio(bool),
    Tab,
    Link,
    Option,
    Menu,
    Disclosure(bool),
    Cell,
    Badge,
    Metric,
    Slider(Scale, i64),
    Progress(Option<f32>),
    Loading(f32),
}

/// A leaf of a widget. Password text contains mask glyphs only.
pub struct Part {
    pub text: Box<str>,
    /// Unabridged value, independent of the row's name and intent.
    pub value: Option<Box<str>>,
    pub accessible_name: Option<Box<str>>,
    pub mark: Mark,
    pub intent: Option<Intent>,
    pub selected: bool,
    pub disabled: bool,
    pub tone: Tone,
    pub weight: f32,
    pub depth: usize,
}

impl Part {
    pub(crate) fn new(text: impl Into<Box<str>>, mark: Mark) -> Self {
        Self {
            text: text.into(),
            value: None,
            accessible_name: None,
            mark,
            intent: None,
            selected: false,
            disabled: false,
            tone: Tone::Neutral,
            weight: 1.,
            depth: 0,
        }
    }
    pub(crate) fn choice(item: crate::Item<'_>, mark: Mark) -> Self {
        Self::new(item.name, mark)
            .value(item.value)
            .tone(item.tone)
            .disabled(!item.enabled)
            .action(Intent::Choose(item.key))
    }
    pub(crate) fn value(mut self, value: Option<&str>) -> Self {
        self.value = value.map(Box::from);
        self
    }
    pub(crate) fn action(mut self, intent: Intent) -> Self {
        self.intent = Some(intent);
        self
    }
    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub(crate) fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub(crate) fn weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }
    pub(crate) fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }
    pub(crate) fn text(text: impl Into<Box<str>>) -> Self {
        Self::new(text, Mark::Text(Alignment::Start))
    }
    pub(crate) fn button(text: impl Into<Box<str>>, intent: Intent) -> Self {
        Self::new(text, Mark::Button).action(intent)
    }
    pub fn fraction(&self) -> Option<f32> {
        match self.mark {
            Mark::Slider(scale, value) => {
                let (min, max, _) = scale.bounds();
                Some((value - min) as f32 / (max - min) as f32)
            }
            Mark::Progress(value) => value,
            Mark::Loading(phase) => Some(phase),
            _ => None,
        }
    }
}
