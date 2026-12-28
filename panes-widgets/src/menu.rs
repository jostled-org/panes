use crate::{Change, ControlError, Focus, Input, Item, Key, Kind, Node, Overlay, choices::unique};
use panes::Rect;

pub struct ContextMenu<'a> {
    key: Key,
    entries: Box<[Node<'a>]>,
}
impl<'a> ContextMenu<'a> {
    /// A missing pointer opens below the keyboard opener.
    pub fn open(
        key: Key,
        view: Rect,
        opener: Node<'_>,
        pointer: Option<(f32, f32)>,
        items: &[Item<'a>],
        focus: &mut Focus,
    ) -> Result<Self, ControlError> {
        unique(items.iter().map(|i| i.key))?;
        let anchor = match pointer {
            Some(point) => point,
            None => (opener.bounds.x, opener.bounds.y + opener.bounds.h),
        };
        let layer = Overlay::menu(key, view, anchor, (224., items.len() as f32 * 36.));
        let height = layer.bounds.h / items.len().max(1) as f32;
        let entries = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let bounds = Rect {
                    y: layer.bounds.y + height * index as f32,
                    h: height,
                    ..layer.bounds
                };
                item.node(bounds, Kind::MenuItem).inside(key)
            })
            .collect::<Box<[_]>>();
        focus.open_from(layer, &entries, Some(opener.key))?;
        Ok(Self { key, entries })
    }
    pub fn entries(&self) -> &[Node<'a>] {
        &self.entries
    }
    pub fn route(&mut self, focus: &mut Focus, input: Input, background: &[Node<'_>]) -> Change {
        if focus.top().is_none_or(|layer| layer.key != self.key) {
            return Change {
                before: focus.current(),
                after: focus.current(),
                ..Change::default()
            };
        }
        let outside = match input {
            Input::Touch(x, y) | Input::Pointer(x, y) => {
                !self.entries.iter().any(|entry| entry.bounds.contains(x, y))
            }
            _ => false,
        };
        if input == Input::Escape || outside {
            return focus.dismiss(background);
        }
        let change = focus.route(&self.entries, input);
        if change.activated.is_none() {
            return change;
        }
        Change {
            before: change.before,
            activated: change.activated,
            ..focus.dismiss(background)
        }
    }
}
