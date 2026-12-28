use panes_widgets::{Intent, Key, Mark, Part, Widget};

/// Stable action identity plus a position for unkeyed content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RowKey {
    Choice(Key),
    Expansion(Key),
    Removal(Key),
    Position(usize),
}

fn identity(row: &[Part], index: usize) -> RowKey {
    match row.iter().find_map(|p| p.intent) {
        Some(Intent::Choose(key)) => RowKey::Choice(key),
        Some(Intent::Expand(key)) => RowKey::Expansion(key),
        Some(Intent::Remove(key)) => RowKey::Removal(key),
        _ => RowKey::Position(index),
    }
}
pub fn row_keys(view: &Widget) -> Vec<RowKey> {
    view.rows()
        .enumerate()
        .map(|(index, row)| identity(row, index))
        .collect()
}
pub(crate) fn lookup(view: &Widget, key: RowKey) -> Option<(usize, &[Part])> {
    view.rows()
        .enumerate()
        .find(|(index, row)| identity(row, *index) == key)
}

/// Text is separate from intents and can include private drafts. No Debug implementation.
pub struct ControlEvent {
    pub key: Key,
    pub intent: Intent,
    pub text: String,
}
pub fn control_event(
    view: &Widget,
    row: RowKey,
    column: usize,
    text: String,
) -> Option<ControlEvent> {
    let (i, parts) = lookup(view, row)?;
    let part = parts.get(column)?;
    let index = view.rows().take(i).map(<[Part]>::len).sum::<usize>() + column;
    let action = view.action(index)?;
    let intent = match part.mark {
        Mark::Slider(scale, old) => {
            let next = text.parse().ok()?;
            let mut slider = panes_widgets::Slider::new(scale, old).ok()?;
            Intent::Set(slider.set(next).ok()??)
        }
        _ => action,
    };
    Some(ControlEvent {
        key: view.key,
        intent,
        text,
    })
}
