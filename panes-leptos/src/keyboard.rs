use crate::{ControlEvent, controls::Snapshot};
use leptos::prelude::*;
use panes_widgets::{Composite, Direction, Intent, Key, Motion};
use std::sync::atomic::{AtomicUsize, Ordering};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent};

#[derive(Clone, Copy)]
pub struct Binding {
    pub view: Snapshot,
    pub send: Callback<ControlEvent>,
    pub scope: usize,
}
impl Binding {
    pub fn new(view: Snapshot, send: Callback<ControlEvent>) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(1);
        Self {
            view,
            send,
            scope: NEXT.fetch_add(1, Ordering::Relaxed),
        }
    }
    pub fn id(self, key: Key, column: usize) -> String {
        format!("panes-{}-{key}-{column}", self.scope)
    }
    pub fn active(self) -> Option<String> {
        self.view
            .with(|w| w.active_cell().map(|(key, column)| self.id(key, column)))
    }
    pub fn dispatch(self, intent: Intent) {
        let key = self
            .view
            .try_with_untracked(|w| w.enabled().then_some(w.key))
            .flatten();
        if let Some(key) = key {
            self.send.run(ControlEvent {
                key,
                intent,
                text: String::new(),
            })
        }
    }
    pub fn handle(self, e: &KeyboardEvent, intent: Intent) {
        e.prevent_default();
        e.stop_propagation();
        self.dispatch(intent);
    }
    pub fn show_active(self) {
        Effect::new(move |_| {
            let element = document().get_element_by_id(&self.active()?)?;
            if element.closest(":focus-within").ok().flatten().is_some() {
                reveal(&element);
            }
            Some(())
        });
    }
}
pub fn reveal(element: &web_sys::Element) {
    let rect = element.get_bounding_client_rect();
    let parent = element.closest(".pl-control").ok().flatten();
    if let Some(container) = parent {
        let bounds = container.get_bounding_client_rect();
        let delta = (rect.top() - bounds.top()).min(0.) + (rect.bottom() - bounds.bottom()).max(0.);
        container.set_scroll_top(container.scroll_top() + delta as i32);
    }
}
pub fn restore_opener() {
    let opener = StoredValue::new_local(
        document()
            .active_element()
            .and_then(|e| e.dyn_into::<HtmlElement>().ok()),
    );
    on_cleanup(move || {
        if let Some(el) = opener.get_value().filter(|el| el.is_connected()) {
            let _ = el.focus();
        }
    });
}
pub fn editing(e: &KeyboardEvent) -> bool {
    e.default_prevented()
        || e.is_composing()
        || e.key_code() == 229
        || e.alt_key()
        || e.meta_key()
        || e.shift_key()
}
pub fn movement(e: &KeyboardEvent, kind: Composite) -> Option<Motion> {
    if editing(e) {
        return None;
    }
    let motion = match (e.ctrl_key(), e.key().as_str()) {
        (true, "Home") => Motion::First,
        (true, "End") => Motion::Last,
        (false, "ArrowLeft") => Motion::Step(Direction::Left),
        (false, "ArrowRight") => Motion::Step(Direction::Right),
        (false, "ArrowUp") => Motion::Step(Direction::Up),
        (false, "ArrowDown") => Motion::Step(Direction::Down),
        (false, "PageDown") => Motion::PageDown,
        (false, "PageUp") => Motion::PageUp,
        (false, "Home") => Motion::Home,
        (false, "End") => Motion::End,
        _ => return None,
    };
    kind.accepts(motion).then_some(motion)
}
