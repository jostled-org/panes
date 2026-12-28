use crate::{
    RowKey,
    controls::{Cell, caption, description},
    fields,
    keyboard::{self, Binding},
};
use leptos::prelude::*;
use panes_widgets::{Composite, Intent, Key, Mark, Motion, Part};
use wasm_bindgen::JsCast;
use web_sys::KeyboardEvent;

fn keys(binding: Binding) -> Vec<Key> {
    binding.view.with(|w| {
        w.parts()
            .filter_map(|p| match p.intent {
                Some(Intent::Choose(key)) => Some(key),
                _ => None,
            })
            .collect()
    })
}
fn read<T>(binding: Binding, key: Key, f: impl FnOnce(&Part) -> T) -> Option<T> {
    binding.view.with(|w| {
        w.parts()
            .find(|p| p.intent == Some(Intent::Choose(key)))
            .map(f)
    })
}

pub fn roving(binding: Binding, kind: Composite) -> impl IntoView {
    let view = binding.view;
    let menu = kind == Composite::Menu;
    let highlighted = RwSignal::new(None);
    let requested = StoredValue::new(menu);
    if menu {
        keyboard::restore_opener()
    }
    let current = Memo::new(move |_| {
        view.with(|w| match kind {
            Composite::Menu => highlighted
                .get()
                .filter(|key| {
                    w.parts()
                        .any(|p| !p.disabled && p.intent == Some(Intent::Choose(*key)))
                })
                .or_else(|| w.menu_step(None, Motion::Home)),
            _ => w.active_cell().map(|cell| cell.0),
        })
    });
    Effect::new(move |_| {
        let key = current.get()?;
        let element = document()
            .get_element_by_id(&binding.id(key, 0))?
            .dyn_into::<web_sys::HtmlElement>()
            .ok()?;
        if requested.get_value() {
            requested.set_value(false);
            let _ = element.focus();
        }
        Some(())
    });
    let role = match menu {
        true => "menu",
        false => "tablist",
    };
    let item_role = match menu {
        true => "menuitem",
        false => "tab",
    };
    let press = move |key, e: KeyboardEvent| {
        if menu
            && e.key() == "Tab"
            && !e.is_composing()
            && !e.ctrl_key()
            && !e.meta_key()
            && !e.alt_key()
        {
            binding.dispatch(Intent::Dismiss);
            return;
        }
        if menu && !keyboard::editing(&e) && !e.ctrl_key() && e.key() == "Escape" {
            binding.handle(&e, Intent::Dismiss);
            return;
        }
        let motion = match keyboard::movement(&e, kind) {
            Some(motion) => motion,
            None => return,
        };
        e.prevent_default();
        e.stop_propagation();
        requested.set_value(true);
        match menu {
            true => highlighted.set(view.with_untracked(|w| w.menu_step(Some(key), motion))),
            false => binding.dispatch(Intent::Navigate {
                from: Some((key, 0)),
                motion,
            }),
        }
    };
    view! {
    <div class="pl-control" role=role data-control=move||view.with(|w|w.key.to_string())
    aria-label=move||view.with(|w|w.name.to_string())>
    <For each=move||keys(binding) key=|key|*key children=move|key|{
    view!{<button type="button" role=item_role id=binding.id(key,0)
    data-tone=move||read(binding,key,|p|format!("{:?}",p.tone))
    aria-description=move||read(binding,key,description).flatten()
    disabled=move||view.with(|w|!w.enabled())||read(binding,key,|p|p.disabled)!=Some(false)
    tabindex=move||match current.get()==Some(key){true=>"0",false=>"-1"}
    aria-selected=move||read(binding,key,|p|p.selected.to_string()).filter(|_|!menu)
    on:keydown=move|e|press(key,e)
    on:click=move|_|binding.dispatch(Intent::Choose(key))>
    {move||read(binding,key,caption)}
    </button>}
    }/>
    </div>}
}

pub fn open(binding: Binding) -> bool {
    binding
        .view
        .with(|w| w.composite().is_some_and(Composite::popup_open))
}
pub fn search_key(binding: Binding, e: KeyboardEvent) {
    if keyboard::editing(&e) || e.ctrl_key() {
        return;
    }
    let intent = binding.view.with_untracked(|w| {
        let kind = w.composite()?;
        match e.key().as_str() {
            "Escape" if kind.popup_open() => Some(Intent::Dismiss),
            "Enter" if kind.popup_open() => w.activate_cursor(),
            _ => keyboard::movement(&e, kind).map(|motion| Intent::Navigate { from: None, motion }),
        }
    });
    if let Some(action) = intent {
        binding.handle(&e, action)
    }
}
pub fn list_id(binding: Binding) -> String {
    format!("panes-results-{}", binding.scope)
}
pub fn search(binding: Binding) -> impl IntoView {
    let view = binding.view;
    let cell = Cell {
        view,
        row: RowKey::Position(0),
        column: 0,
        send: binding.send,
    };
    let input = fields::editor(cell, Mark::Field, Some(binding));
    binding.show_active();
    let label = move || view.with(|w| w.name.to_string());
    view! {
    <div class="pl-control" role="group" data-control=move||view.with(|w|w.key.to_string()) aria-label=label>
    {input}
    <div role="listbox" aria-label=label id=list_id(binding) hidden=move||!open(binding)>
    <For each=move||keys(binding) key=|key|*key children=move|key|{
    view!{<button type="button" role="option" tabindex="-1" id=binding.id(key,0)
    data-tone=move||read(binding,key,|p|format!("{:?}",p.tone))
    aria-description=move||read(binding,key,description).flatten()
    aria-selected=move||view.with(|w|(w.active_cell()==Some((key,0))).to_string())
    disabled=move||view.with(|w|!w.enabled())||read(binding,key,|p|p.disabled)!=Some(false)
    on:mousedown=move|e:web_sys::MouseEvent|e.prevent_default()
    on:click=move|_|binding.dispatch(Intent::Choose(key))>
    {move||read(binding,key,caption)}</button>}
    }/>
    </div>
    <Show when=move||open(binding)&&keys(binding).is_empty()><span role="status">"No matching results"</span></Show>
    </div>}
}
