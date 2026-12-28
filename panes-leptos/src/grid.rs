use crate::{
    ControlEvent, RowKey,
    controls::Snapshot,
    identity::{lookup, row_keys},
};
use leptos::{html, prelude::*};
use panes_widgets::{Intent, Structure, Widget};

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
        let keys = pool.read();
        let focus = focused.get_value()?;
        if !keys.iter().any(|pair| pair.0 == focus) {
            let _ = node.get()?.focus();
        }
        Some(())
    });
    view! {
    <div class="pl-control" role="grid" tabindex="-1" node_ref=node
    data-control=move||view.with(|w|w.key.to_string()) aria-label=move||view.with(|w|w.name.to_string())
    aria-disabled=move||view.with(|w|(!w.enabled()).then_some("true"))
    aria-rowcount=move||view.with(|w|match w.structure{Structure::Grid{total,..}=>total,_=>0})
    on:wheel=move|e|wheel(view,send,e)
    on:focusout=move|_|focused.set_value(None)>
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
fn keyboard(
    view: Snapshot,
    send: Callback<ControlEvent>,
    column: usize,
    e: web_sys::KeyboardEvent,
) {
    let action = view.with_untracked(|w| {
        let resize = |step| {
            Some(ControlEvent {
                key: w.key,
                intent: Intent::ResizeColumn(column, step),
                text: String::new(),
            })
        };
        let page = w.rows().count() as isize;
        match e.key().as_str() {
            "PageUp" => scroll(w, -page),
            "PageDown" => scroll(w, page),
            "ArrowLeft" if e.shift_key() && w.enabled() => resize(-10),
            "ArrowRight" if e.shift_key() && w.enabled() => resize(10),
            _ => None,
        }
    });
    if let Some(action) = action {
        e.prevent_default();
        send.run(action)
    }
}

fn row(
    w: &Widget,
    view: Snapshot,
    key: RowKey,
    send: Callback<ControlEvent>,
    focused: StoredValue<Option<RowKey>>,
) -> Option<impl IntoView + use<>> {
    let (index, parts) = lookup(w, key)?;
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
            <button type="button" disabled=disabled on:focus=move|_|focused.set_value(Some(key))
            on:keydown=move|e|keyboard(view,send,column,e)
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
