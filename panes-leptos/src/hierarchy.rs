use crate::{
    RowKey,
    identity::lookup,
    keyboard::{self, Binding},
};
use leptos::{html, prelude::*};
use panes_widgets::{Composite, Intent, Mark, Widget};
use web_sys::KeyboardEvent;

fn action(w: &Widget, kind: Composite, e: &KeyboardEvent) -> Option<Intent> {
    let (key, _) = w.active_cell()?;
    match e.key().as_str() {
        "Enter" => w.activate_cursor(),
        " " => Some(Intent::Choose(key)),
        _ => keyboard::movement(e, kind).map(|motion| Intent::Navigate { from: None, motion }),
    }
}
pub fn tree(binding: Binding, kind: Composite) -> impl IntoView {
    let view = binding.view;
    let grid = kind == Composite::TreeGrid;
    let role = match grid {
        true => "treegrid",
        false => "tree",
    };
    let root = NodeRef::<html::Div>::new();
    let press = move |e: KeyboardEvent| {
        if keyboard::editing(&e) || e.ctrl_key() && !matches!(e.key().as_str(), "Home" | "End") {
            return;
        }
        let intent = view.with_untracked(|w| action(w, kind, &e));
        if let Some(intent) = intent {
            binding.handle(&e, intent)
        }
    };
    let click = move |intent| {
        if let Some(node) = root.get_untracked() {
            let _ = node.focus();
        }
        binding.dispatch(intent)
    };
    binding.show_active();
    view! {
    <div node_ref=root class="pl-control" data-control=move||view.with(|w|w.key.to_string()) role=role
    aria-label=move||view.with(|w|w.name.to_string()) tabindex=move||view.with(|w|match w.enabled(){true=>"0",false=>"-1"})
    aria-disabled=move||view.with(|w|(!w.enabled()).then_some("true"))
    on:keydown=press aria-activedescendant=move||binding.active()>
    <For each=move||view.with(|w|crate::row_keys(w)) key=|key|*key children=move|identity|{
    move||view.with(|w|row(w,binding,grid,identity,click))
    }/>
    </div>}
}
fn row<F: Fn(Intent) + Copy + Send + 'static>(
    w: &Widget,
    binding: Binding,
    grid: bool,
    identity: RowKey,
    click: F,
) -> Option<impl IntoView + use<F>> {
    let (_, parts) = lookup(w, identity)?;
    let key = match identity {
        RowKey::Choice(key) | RowKey::Expansion(key) => key,
        _ => return None,
    };
    let indent = parts.first()?;
    let expanded = match indent.mark {
        Mark::Disclosure(open) => Some(open.to_string()),
        _ => None,
    };
    let role = match grid {
        true => "row",
        false => "treeitem",
    };
    let disabled = !w.enabled();
    let name = parts.get(1).filter(|_| !grid).map(|p| p.text.to_string());
    let mut disclosure = expanded.as_ref().map(|state| {
        view! {<button class="pl-disclosure" type="button" disabled=disabled tabindex="-1"
        aria-expanded=state.clone() aria-label=indent.accessible_name.as_deref().map(str::to_owned)
        on:click=move|_|click(Intent::Expand(key))></button>}
    });
    let active_cell = w.active_cell();
    let cells=parts.iter().skip(1).enumerate().map(|(col,part)|{
        let cell_id=grid.then(||binding.id(key,col));
        let active=active_cell==Some((key,col));
        let branch=disclosure.take();
        let label=part.text.to_string();
        view!{
        <div class="pl-cell" class:pl-active=active role=grid.then_some("gridcell") id=cell_id
          aria-expanded=expanded.clone().filter(|_|grid && col==0)>
        {branch}<button type="button" tabindex="-1" disabled=disabled on:click=move|_|click(Intent::Choose(key))>{label}</button></div>}
    }).collect_view();
    Some(view! {
    <div class="pl-row" role=role data-row=key.to_string() id=(!grid).then(||binding.id(key,0))
    aria-expanded=expanded aria-label=name attr:aria-level=indent.depth+1 aria-selected=parts.iter().any(|p|p.selected).to_string()
    style=format!("padding-inline-start:{}em",indent.depth)>
    {cells}</div>})
}
