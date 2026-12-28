use crate::{
    Checkbox, ChoiceMode, Choices, DateTimePicker, IconButton, Intent, Item, Key, Kind, Label,
    Mark, MultiSelect, NumericInput, Part, Slider, TextInput, Toggle, Widget,
};
use panes::Rect;

impl Widget {
    pub fn label(key: Key, label: Label<'_>) -> Self {
        Self::new(key, label.text, Kind::Label).line(Part::new(label.text, Mark::Text(label.align)))
    }
    pub fn button(key: Key, name: &str) -> Self {
        Self::new(key, name, Kind::Button).line(Part::button(name, Intent::Activate))
    }
    pub fn icon_button(icon: &IconButton<'_, impl AsRef<str>>) -> Self {
        let node = icon.button;
        Self::new(node.key, node.name, node.kind)
            .state(node.state)
            .line(Part::new(icon.icon.as_ref(), Mark::Icon).action(Intent::Activate))
    }
    pub fn editor(key: Key, name: &str, edit: &TextInput) -> Self {
        let node = edit.node(key, Rect::default(), name);
        let mark = match (node.kind, edit.is_multiline()) {
            (Kind::Password, _) => Mark::Password,
            (_, true) => Mark::Multiline,
            _ => Mark::Field,
        };
        let view = Self::new(key, name, node.kind)
            .state(node.state)
            .line(Part::new(edit.display().into_owned(), mark).action(Intent::Edit));
        #[cfg(feature = "egui")]
        let view = Self {
            password: (node.kind == Kind::Password).then(|| edit.text().into()),
            ..view
        };
        view
    }
    pub fn checkbox(key: Key, name: &str, value: Checkbox) -> Self {
        Self::new(key, name, Kind::Checkbox)
            .line(Part::new(name, Mark::Check(value)).action(Intent::Toggle))
    }
    pub fn toggle(key: Key, name: &str, value: &Toggle) -> Self {
        Self::new(key, name, Kind::Switch)
            .line(Part::new(name, Mark::Switch(value.on())).action(Intent::Toggle))
    }
    pub fn slider(key: Key, name: &str, value: &Slider) -> Self {
        let mark = Mark::Slider(value.scale(), value.value());
        Self::new(key, name, Kind::Slider)
            .line(Part::new(value.value().to_string(), mark).action(Intent::Set(value.value())))
    }
    pub fn number(key: Key, name: &str, value: &NumericInput) -> Self {
        Self::new(key, name, Kind::Number)
            .line(Part::new(value.draft(), Mark::Number).action(Intent::Edit))
    }
    pub fn date_time(
        key: Key,
        name: &str,
        picker: &DateTimePicker,
    ) -> Result<Self, crate::ControlError> {
        let text = picker
            .value()
            .format(&time::format_description::well_known::Rfc3339)
            .map_err(|_| crate::ControlError::InvalidDate)?;
        let mut view = Self::new(key, name, Kind::DateTime)
            .line(Part::new(text, Mark::Date).action(Intent::Edit));
        for (unit, seconds) in [("day", 86400), ("hour", 3600), ("minute", 60)] {
            view.push([-seconds, seconds].map(|step| {
                let sign = match step < 0 {
                    true => "−",
                    false => "+",
                };
                Part::button(format!("{sign}1 {unit}"), Intent::AdjustSeconds(step))
                    .disabled(!picker.can_adjust(step))
            }));
        }
        Ok(view)
    }
    pub fn multi_select(key: Key, name: &str, items: &[Item<'_>], values: &MultiSelect) -> Self {
        let mut view = Self::new(key, name, Kind::Group);
        for item in items {
            let check = match values.contains(item.key) {
                true => Checkbox::Checked,
                false => Checkbox::Unchecked,
            };
            view.push([Part::new(item.name, Mark::Check(check))
                .disabled(!item.enabled)
                .action(Intent::Choose(item.key))]);
        }
        view
    }
    /// Select, sidebar, tabs, radio group, combobox or command palette.
    pub fn choices(key: Key, name: &str, list: &Choices<'_>) -> Self {
        let mut view = Self::choice_header(key, name, list);
        let open = list.is_open();
        view.composite = match list.mode() {
            ChoiceMode::Tabs => Some(crate::Composite::Tabs),
            ChoiceMode::ComboBox => Some(crate::Composite::ComboBox { open }),
            ChoiceMode::Commands => Some(crate::Composite::Commands { open }),
            _ => None,
        };
        if !list.is_open() {
            return view;
        }
        let parts = list.matches().map(|item| choice(list, item));
        let start = view.lines.len();
        match list.mode() {
            ChoiceMode::Tabs => view.push(parts),
            _ => parts.for_each(|part| view.push([part])),
        }
        view.choose_cursor(list.cursor());
        if view.lines.len() == start {
            view.push([Part::text("No matching results")]);
        }
        view
    }
    fn choice_header(key: Key, name: &str, list: &Choices<'_>) -> Self {
        match list.mode() {
            ChoiceMode::Select => Self::new(key, name, Kind::Select).line(
                Part::new(list.display(), Mark::Disclosure(list.is_open())).action(Intent::Open),
            ),
            ChoiceMode::ComboBox | ChoiceMode::Commands => Self::new(key, name, Kind::ComboBox)
                .line(Part::new(list.display(), Mark::Field).action(Intent::Edit)),
            _ => Self::new(key, name, Kind::Group),
        }
    }
}

fn choice(list: &Choices<'_>, item: Item<'_>) -> Part {
    let selected = list.selected() == Some(item.key);
    let mark = match list.mode() {
        ChoiceMode::Radio => Mark::Radio(selected),
        ChoiceMode::Tabs => Mark::Tab,
        ChoiceMode::Sidebar => Mark::Link,
        ChoiceMode::Commands => Mark::Menu,
        _ => Mark::Option,
    };
    Part::new(item.name, mark)
        .selected(selected)
        .disabled(!item.enabled)
        .action(Intent::Choose(item.key))
}
