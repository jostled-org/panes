use crate::controls::Cell;
use crate::{keyboard::Binding, options};
use leptos::{html, prelude::*};
use panes_widgets::{Checkbox, Mark, State};

pub fn editor(cell: Cell, mark: Mark, combo: Option<Binding>) -> AnyView {
    let composing = RwSignal::new(false);
    let committed = StoredValue::new(false);
    let name = move || cell.view.with(|w| w.name.to_string());
    let readonly = move || cell.view.with(|w| w.state == State::ReadOnly);
    let invalid = move || {
        cell.view
            .with(|w| (w.state == State::Invalid).then_some("true"))
    };
    let input = move |e: web_sys::Event| {
        if composing.get_untracked() {
            return;
        }
        let duplicate = committed.get_value();
        committed.set_value(false);
        if !duplicate {
            cell.dispatch(event_target_value(&e))
        }
    };
    let start = move |_| composing.set(true);
    let finish = move |e: web_sys::CompositionEvent| {
        composing.set(false);
        committed.set_value(true);
        leptos::task::spawn_local(async move {
            committed.try_set_value(false);
        });
        cell.dispatch(event_target_value(&e));
    };
    let sync = move |value: String| {
        let text = cell.text();
        (!composing.get_untracked() && value != text).then_some(text)
    };
    if matches!(mark, Mark::Multiline) {
        let field = NodeRef::<html::Textarea>::new();
        Effect::new(move |_| {
            let node = field.get()?;
            sync(node.value()).map(|text| node.set_value(&text))?;
            Some(())
        });
        return view!{<textarea node_ref=field aria-label=name readonly=readonly aria-invalid=invalid disabled=move||cell.disabled() on:input=input on:compositionstart=start on:compositionend=finish></textarea>}.into_any();
    }
    let field = NodeRef::<html::Input>::new();
    let kind = match mark {
        Mark::Password => "password",
        _ => "text",
    };
    Effect::new(move |_| {
        let node = field.get()?;
        if kind != "password" {
            sync(node.value()).map(|text| node.set_value(&text))?;
        }
        Some(())
    });
    let press = move |e| {
        if let Some(binding) = combo.filter(|_| !composing.get_untracked()) {
            options::search_key(binding, e)
        }
    };
    view!{<input node_ref=field type=kind role=combo.map(|_|"combobox") aria-autocomplete=combo.map(|_|"list")
 aria-expanded=move||combo.map(|b|options::open(b).to_string()) aria-controls=combo.map(options::list_id)
 aria-activedescendant=move||combo.and_then(Binding::active) on:keydown=press aria-label=name readonly=readonly aria-invalid=invalid
 inputmode=matches!(mark,Mark::Number).then_some("decimal")
 title=matches!(mark,Mark::Date).then_some("RFC 3339 with UTC offset")
 disabled=move||cell.disabled() on:input=input on:compositionstart=start on:compositionend=finish/>}.into_any()
}
pub fn check(cell: Cell, mark: Mark) -> AnyView {
    let radio = matches!(mark, Mark::Radio(_));
    let kind = match radio {
        true => "radio",
        false => "checkbox",
    };
    let checked = move || {
        cell.read(|p, _| {
            matches!(
                p.mark,
                Mark::Check(Checkbox::Checked) | Mark::Switch(true) | Mark::Radio(true)
            )
        }) == Some(true)
    };
    let mixed =
        move || cell.read(|p, _| matches!(p.mark, Mark::Check(Checkbox::Mixed))) == Some(true);
    view! {<label><input type=kind role=matches!(mark,Mark::Switch(_)).then_some("switch")
    name=move||radio.then(||cell.view.with(|v|format!("group-{}",v.key)))
    aria-description=move||cell.description()
    prop:checked=checked prop:indeterminate=mixed disabled=move||cell.disabled()
    on:change=move|_|cell.dispatch(String::new())/>{move||cell.caption()}</label>}
    .into_any()
}
pub fn slider(cell: Cell) -> AnyView {
    let bounds = move || {
        cell.read(|p, _| match p.mark {
            Mark::Slider(scale, _) => scale.bounds(),
            _ => (0, 0, 1),
        })
    };
    view!{<input type="range" min=move||bounds().map(|b|b.0) max=move||bounds().map(|b|b.1) step=move||bounds().map(|b|b.2)
 prop:value=move||cell.text() disabled=move||cell.disabled() aria-label=move||cell.view.with(|w|w.name.to_string())
 on:input=move|e|cell.dispatch(event_target_value(&e))/>
 <output>{move||cell.text()}</output>}.into_any()
}
