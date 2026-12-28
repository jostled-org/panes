use crate::{
    ControlEvent, RowKey,
    controls::Snapshot,
    identity::{lookup, row_keys},
};
use leptos::{html, prelude::*};
use panes_widgets::{Composite, Intent, Structure, Widget};
use wasm_bindgen::JsCast;

/// Reuse a bounded set of row views. A visible key keeps its slot when the window moves.
fn slots(widget: &Widget, previous: &[(RowKey, usize)]) -> Vec<(RowKey, usize)> {
    let keys = row_keys(widget);
    let mut vacant = (0..keys.len()).filter(|slot| {
        !previous
            .iter()
            .any(|(key, old)| slot == old && keys.contains(key))
    });
    keys.iter()
        .enumerate()
        .map(|(i, key)| {
            let slot = previous
                .iter()
                .find(|(old, slot)| old == key && *slot < keys.len())
                .map(|r| r.1);
            (
                *key,
                match slot.or_else(|| vacant.next()) {
                    Some(slot) => slot,
                    None => i,
                },
            )
        })
        .collect()
}

pub fn grid(view: Snapshot, send: Callback<ControlEvent>) -> impl IntoView {
    let pool = Memo::new(move |prior: Option<&Vec<(RowKey, usize)>>| {
        view.with(|w| {
            slots(
                w,
                match prior {
                    Some(p) => p,
                    None => &[],
                },
            )
        })
    });
    let order = move || pool.with(|pairs| pairs.iter().map(|p| p.1).collect::<Vec<_>>());
    let node = NodeRef::<html::Div>::new();
    let focused = StoredValue::new(None);
    Effect::new(move |_| {
        let root = node.get()?;
        let inside = root.contains(document().active_element().as_deref().map(AsRef::as_ref));
        if !inside && document().active_element() != document().body().map(Into::into) {
            focused.set_value(None)
        }
        let target = view.with(|w| w.active_cell());
        let (key, column) = focused.get_value()?;
        let visible = pool.with(|keys| keys.iter().any(|pair| pair.0 == RowKey::Choice(key)));
        let next = target.or(visible.then_some((key, column)));
        match next {
            Some((id, col)) => focus_button(&root, id, col),
            None => {
                let _ = root.focus();
            }
        }
        Some(())
    });
    view! {
    <div class="pl-control" role="grid" tabindex="-1" node_ref=node
    data-control=move||view.with(|w|w.key.to_string()) aria-label=move||view.with(|w|w.name.to_string())
    aria-disabled=move||view.with(|w|(!w.enabled()).then_some("true"))
    aria-rowcount=move||view.with(|w|match w.structure{Structure::Grid{total,..}=>total,_=>0})
    on:wheel=move|e|wheel(view,send,e)
    on:keydown=move|e:web_sys::KeyboardEvent|{
        if e.default_prevented() || crate::keyboard::movement(&e,Composite::Grid).is_none(){return}
        let first=view.with_untracked(|w|w.rows().next()?.first()?.intent);
        if let Some(Intent::Choose(key))=first{focused.set_value(Some((key,0)));keyboard(view,send,(key,0),e)}
    }
    on:focusout=move|e:web_sys::FocusEvent|{if e.related_target().is_some(){focused.set_value(None)}}>
    <For each=order key=|slot|*slot children=move|slot|{
        move||{
            let key=pool.with(|pairs|pairs.iter().find(|p|p.1==slot).map(|p|p.0))?;
            view.with(|w|row(w,view,key,send,focused))
        }
    }/>
    </div>}
}

fn wheel(view: Snapshot, send: Callback<ControlEvent>, e: web_sys::WheelEvent) {
    if e.ctrl_key() || e.delta_y() == 0. {
        return;
    }
    let step = match e.delta_y() > 0. {
        true => 1,
        false => -1,
    };
    if let Some(action) = view.with_untracked(|w| scroll(w, step)) {
        e.prevent_default();
        send.run(action)
    }
}
fn scroll(w: &Widget, amount: isize) -> Option<ControlEvent> {
    match w.structure {
        Structure::Grid { first, total, .. }
            if w.enabled()
                && ((amount < 0 && first > 0)
                    || (amount > 0 && first + w.rows().count() < total)) =>
        {
            Some(ControlEvent {
                key: w.key,
                intent: Intent::Scroll(amount),
                text: String::new(),
            })
        }
        _ => None,
    }
}

fn row(
    w: &Widget,
    view: Snapshot,
    key: RowKey,
    send: Callback<ControlEvent>,
    focused: StoredValue<Option<(u64, usize)>>,
) -> Option<impl IntoView + use<>> {
    let (index, parts) = lookup(w, key)?;
    let id = match key {
        RowKey::Choice(id) => id,
        _ => return None,
    };
    let current = w.active_cell();
    let first = match w.structure {
        Structure::Grid { first, .. } => first,
        _ => 0,
    };
    let cells = parts
        .iter()
        .enumerate()
        .map(|(column, p)| {
            let cell = crate::controls::Cell {
                view,
                row: key,
                column,
                send,
            };
            let style = format!("flex-grow:{}", p.weight);
            let disabled = p.disabled || !w.enabled();
            view! {
            <div class="pl-cell" role="gridcell" style=style>
            <button type="button" data-column=column tabindex=tab_index(current,(id,column),index) disabled=disabled on:focus=move|_|focused.set_value(Some((id,column)))
            on:keydown=move|e|keyboard(view,send,(id,column),e)
            on:click=move|_|cell.dispatch(String::new())>{p.text.to_string()}</button>
            </div>}
        })
        .collect_view();
    let selected = parts.iter().any(|p| p.selected);
    Some(
        view! {<div class="pl-row" role="row" data-row=crate::semantics::key(key)
        aria-selected=selected.to_string() aria-rowindex=first+index+1>{cells}</div>},
    )
}

fn tab_index(current: Option<(u64, usize)>, cell: (u64, usize), index: usize) -> i32 {
    match current {
        Some(active) if active == cell => 0,
        None if index == 0 && cell.1 == 0 => 0,
        _ => -1,
    }
}
fn focus_button(root: &web_sys::HtmlDivElement, row: u64, column: usize) {
    let selector = format!("[data-row='{row}'] [data-column='{column}']");
    let target = root
        .query_selector(&selector)
        .ok()
        .flatten()
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(element) = target {
        let _ = element.focus();
    }
}
fn keyboard(
    view: Snapshot,
    send: Callback<ControlEvent>,
    from: (u64, usize),
    e: web_sys::KeyboardEvent,
) {
    if e.default_prevented()
        || e.is_composing()
        || e.meta_key()
        || e.alt_key()
        || !view.with_untracked(|w| w.enabled())
    {
        return;
    }
    let action = match (e.shift_key(), e.ctrl_key(), e.key().as_str()) {
        (true, false, "ArrowLeft") => Some(Intent::ResizeColumn(from.1, -10)),
        (true, false, "ArrowRight") => Some(Intent::ResizeColumn(from.1, 10)),
        _ => crate::keyboard::movement(&e, Composite::Grid).map(|motion| Intent::Navigate {
            from: Some(from),
            motion,
        }),
    };
    if let Some(intent) = action {
        e.prevent_default();
        e.stop_propagation();
        send.run(ControlEvent {
            key: view.with_untracked(|w| w.key),
            intent,
            text: String::new(),
        })
    }
}
