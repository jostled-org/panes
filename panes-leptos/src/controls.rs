use crate::{
    ControlEvent, RowKey, fields,
    identity::{control_event, lookup, row_keys},
    semantics,
};
use leptos::{html, prelude::*};
use panes_widgets::{Intent, Mark, Part, State, Structure, Widget};
use std::sync::Arc;

pub type Snapshot = Signal<Arc<Widget>>;
#[derive(Clone, Copy)]
pub(crate) struct Cell {
    pub view: Snapshot,
    pub row: RowKey,
    pub column: usize,
    pub send: Callback<ControlEvent>,
}
impl Cell {
    pub fn read<T>(self, f: impl FnOnce(&Part, &Widget) -> T) -> Option<T> {
        self.view.with(|w| {
            let p = lookup(w, self.row)?.1.get(self.column)?;
            Some(f(p, w))
        })
    }
    pub fn text(self) -> String {
        self.read(|p, _| p.text.to_string()).into_iter().collect()
    }
    pub fn description(self) -> Option<String> {
        self.read(|p, _| description(p)).flatten()
    }
    pub fn caption(self) -> Option<AnyView> {
        self.read(|p, _| caption(p))
    }
    pub fn disabled(self) -> bool {
        self.read(|p, w| {
            p.disabled
                || (!w.enabled() && !(w.state == State::ReadOnly && p.intent == Some(Intent::Edit)))
        }) != Some(false)
    }
    pub fn dispatch(self, text: String) {
        let event = self
            .view
            .try_with_untracked(|v| control_event(v, self.row, self.column, text))
            .flatten();
        if let Some(event) = event {
            self.send.run(event)
        }
    }
}

pub(crate) fn description(part: &Part) -> Option<String> {
    part.value
        .as_deref()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub(crate) fn caption(part: &Part) -> AnyView {
    let name = part.text.to_string();
    match description(part) {
        None => name.into_any(),
        Some(value) => view! {
            <span class="pl-pair"><span>{name}</span><span aria-hidden="true">{value}</span></span>
        }
        .into_any(),
    }
}

#[component]
pub fn Control(#[prop(into)] view: Snapshot, on_action: Callback<ControlEvent>) -> impl IntoView {
    use panes_widgets::Composite;
    let binding = crate::keyboard::Binding::new(view, on_action);
    match view.with_untracked(|w| w.composite()) {
        Some(Composite::Grid) => return crate::grid::grid(view, on_action).into_any(),
        Some(kind @ (Composite::Tabs | Composite::Menu)) => {
            return crate::options::roving(binding, kind).into_any();
        }
        Some(Composite::ComboBox { .. } | Composite::Commands { .. }) => {
            return crate::options::search(binding).into_any();
        }
        Some(kind @ (Composite::Tree | Composite::TreeGrid)) => {
            return crate::hierarchy::tree(binding, kind).into_any();
        }
        None => (),
    }
    let rows = move || {
        view.with(|w| {
            row_keys(w)
                .into_iter()
                .zip(w.rows())
                .map(|(key, row)| {
                    let shape = row
                        .iter()
                        .map(|p| (std::mem::discriminant(&p.mark), p.intent.is_some()))
                        .collect::<Vec<_>>();
                    (w.key, key, shape)
                })
                .collect::<Vec<_>>()
        })
    };
    view! {
    <div class="pl-control" data-control=move||view.with(|w|w.key.to_string())
    role=move||view.with(|w|semantics::role(w))
    aria-label=move||view.with(|w|w.name.to_string())
    aria-invalid=move||view.with(|w|(w.state==State::Invalid).then_some("true"))
    aria-busy=move||view.with(|w|(w.state==State::Busy).then_some("true"))
    aria-disabled=move||view.with(|w|(w.state==State::Disabled).then_some("true"))
    aria-rowcount=move||view.with(|w|match w.structure{Structure::Grid{total,..}=>Some(total.to_string()),_=>None})>
    <For each=rows key=|r|r.clone() children=move|(_,key,shape)|row_view(view,key,shape.len(),on_action)/>
    </div>}.into_any()
}
fn row_view(
    view: Snapshot,
    key: RowKey,
    columns: usize,
    send: Callback<ControlEvent>,
) -> impl IntoView {
    let cells = (0..columns)
        .map(|column| {
            cell_view(Cell {
                view,
                row: key,
                column,
                send,
            })
        })
        .collect_view();
    let data = move || view.with(|w| semantics::row_metadata(w, key));
    view! {
    <div class="pl-row" data-row=semantics::key(key)
    role=move||view.with(|w|(w.structure!=Structure::Plain).then_some("row"))
    attr:aria-level=move||data().level aria-expanded=move||data().expanded
    aria-selected=move||data().selected aria-rowindex=move||data().index>{cells}</div>}
}
fn cell_view(cell: Cell) -> impl IntoView {
    let content = untrack(|| {
        match cell.read(|p, w| {
            (
                p.mark,
                p.intent.is_some(),
                semantics::cell_role(w.structure, p),
            )
        }) {
            Some((mark, action, role)) => (part_view(cell, mark, action), role),
            None => (().into_any(), None),
        }
    });
    let (part, role) = content;
    let sort = move || {
        cell.read(|_, w| semantics::sort(w.structure, cell.column))
            .flatten()
            .filter(|_| role == Some("columnheader"))
    };
    view! {
    <div class="pl-cell" role=role aria-sort=sort
    data-tone=move||cell.read(|p,_|format!("{:?}",p.tone))
    style=move||cell.read(|p,_|format!("flex-grow:{};padding-inline-start:{}em",p.weight,p.depth.min(12)))>
    {part}</div>}
}
fn part_view(cell: Cell, mark: Mark, action: bool) -> AnyView {
    let text = move || cell.text();
    match mark{
 Mark::Field|Mark::Multiline|Mark::Password|Mark::Number|Mark::Date=>fields::editor(cell,mark,None),
 Mark::Check(_)|Mark::Radio(_)|Mark::Switch(_)=>fields::check(cell,mark),
 Mark::Slider(..)=>fields::slider(cell),
 Mark::Metric=>view!{<output>{text}</output>}.into_any(),
 Mark::Progress(_)|Mark::Loading(_)=>view!{<progress max="1" value=move||cell.read(|p,_|p.fraction()).flatten() aria-label=move||cell.view.with(|w|w.name.to_string())></progress><span>{text}</span>}.into_any(),
 Mark::Heading if !action=>view!{<strong>{text}</strong>}.into_any(),
 _ if action=>button(cell,mark),
 _=>view!{<span>{text}</span>}.into_any()
 }
}
fn button(cell: Cell, mark: Mark) -> AnyView {
    let role = matches!(mark, Mark::Tab).then_some("tab");
    let expanded = move || {
        cell.read(|p, _| match p.mark {
            Mark::Disclosure(b) => Some(b.to_string()),
            _ => None,
        })
        .flatten()
    };
    let selected = move || cell.read(|p, _| p.selected.to_string());
    view! {
    <button type="button" role=role disabled=move||cell.disabled()
    aria-label=move||cell.read(semantics::button_name).flatten()
    aria-description=move||cell.description()
    aria-expanded=expanded aria-selected=move||selected().filter(|_|role.is_some())
    aria-pressed=move||selected().filter(|_|matches!(mark,Mark::Cell|Mark::Option|Mark::Link))
    on:click=move|_|cell.dispatch(String::new())>{move||cell.caption()}</button>
    }
    .into_any()
}

/// Native dialog management keeps the opener and its focus history in the browser.
#[component]
pub fn Modal(
    #[prop(into)] open: Signal<bool>,
    title: String,
    on_dismiss: Callback<()>,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<html::Dialog>::new();
    Effect::new(move |_| {
        let dialog = node.get()?;
        match (open.get(), dialog.open()) {
            (true, false) => dialog.show_modal().ok()?,
            (false, true) => dialog.close(),
            _ => (),
        }
        Some(())
    });
    view! {<dialog class="pl-modal" node_ref=node aria-label=title on:keydown=move|e|contain_tab(node,e) on:cancel=move|e:web_sys::Event|{e.prevent_default();on_dismiss.run(())}>{children()}</dialog>}
}

fn contain_tab(node: NodeRef<html::Dialog>, event: web_sys::KeyboardEvent) {
    use wasm_bindgen::JsCast;
    if event.key() != "Tab" {
        return;
    }
    let dialog = match node.get_untracked() {
        Some(element) => element,
        None => return,
    };
    let query =
        "button,input:not([type=hidden]),select,textarea,a[href],[tabindex],[contenteditable=true]";
    let nodes = match dialog.query_selector_all(query) {
        Ok(nodes) => nodes,
        Err(_) => return,
    };
    let mut focusable = (0..nodes.length())
        .filter_map(|i| nodes.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|el| el.tab_index() >= 0 && !el.has_attribute("disabled") && el.offset_width() > 0);
    let first = match focusable.next() {
        Some(el) => el,
        None => {
            event.prevent_default();
            return;
        }
    };
    let last = match focusable.next_back() {
        Some(el) => el,
        None => first.clone(),
    };
    let (edge, target) = match event.shift_key() {
        true => (first, last),
        false => (last, first),
    };
    if document().active_element().as_ref() == Some(edge.as_ref()) {
        event.prevent_default();
        let _ = target.focus();
    }
}
