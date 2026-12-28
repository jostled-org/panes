use crate::fixtures::Showcase;
use leptos::prelude::*;
use panes_leptos::{Control, ControlEvent, Modal};
use panes_widgets::{ControlError, Grid, Intent, Order, Row, Table, TextInput, Widget};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Status {
    ticks: RwSignal<u32>,
    error: RwSignal<String>,
}
impl Status {
    fn record(self, outcome: Result<(), ControlError>) {
        self.ticks.update(|n| *n += 1);
        self.error.set(match outcome {
            Ok(()) => String::new(),
            Err(e) => e.to_string(),
        });
    }
}
pub fn gallery(ticks: RwSignal<u32>, error: RwSignal<String>) -> AnyView {
    let status = Status { ticks, error };
    match build(status) {
        Ok(view) => view,
        Err(e) => {
            error.set(e.to_string());
            ().into_any()
        }
    }
}
fn build(status: Status) -> Result<AnyView, ControlError> {
    let model = Showcase::new()?;
    let views = model.views()?;
    let model = StoredValue::new(model);
    let catalog = views
        .into_iter()
        .map(move |widget| {
            let title = format!("{:02}  ·  {}", widget.key, widget.name);
            let is_menu=widget.key==30;
            let open=RwSignal::new(!is_menu);
            let snapshot = RwSignal::new(Arc::new(widget));
            let action = Callback::new(move |event: ControlEvent| {
                if is_menu && matches!(event.intent,Intent::Choose(_)|Intent::Dismiss){open.set(false)}
                if event.key == 23 {
                    status.record(Ok(()));
                    return;
                }
                let result = model.try_update_value(|m| refresh(m, event, snapshot));
                if let Some(outcome) = result {
                    status.record(outcome)
                }
            });
            let trigger=is_menu.then(||view!{<button id="menu-opener" aria-haspopup="menu" aria-expanded=move||open.get().to_string() on:click=move|_|open.set(true)>"Open menu"</button>});
            view! {<article><h3>{title}</h3>{trigger}<Show when=move||open.get()><Control view=snapshot on_action=action/></Show></article>}
        })
        .collect_view();
    let board = board(status)?;
    let grid = virtual_grid(status)?;
    Ok(view!{<h2>"Station monitor"</h2>{badges()}{board}<h2>"Control catalog"</h2><section id="catalog" class="samples">{catalog}</section>{grid}}.into_any())
}

fn badges() -> impl IntoView {
    use panes_widgets::{Badge, Tone};
    let tones = [
        (Tone::Accent, "Selected"),
        (Tone::Success, "Online"),
        (Tone::Warning, "Delayed"),
        (Tone::Error, "Offline"),
    ];
    let badges = tones
        .into_iter()
        .enumerate()
        .map(|(index, (tone, text))| {
            let badge = Widget::badge(100 + index as u64, &Badge { tone, text });
            let snapshot = RwSignal::new(Arc::new(badge));
            view! {<Control view=snapshot on_action=Callback::new(drop)/>}
        })
        .collect_view();
    view! {<div id="tones" class="actions">{badges}</div>}
}
fn refresh(
    model: &mut Showcase,
    event: ControlEvent,
    snapshot: RwSignal<Arc<Widget>>,
) -> Result<(), ControlError> {
    model.apply(event.key, event.intent, &event.text)?;
    let next = model
        .views()?
        .into_iter()
        .find(|w| w.key == event.key)
        .ok_or(ControlError::InvalidValue)?;
    snapshot.set(Arc::new(next));
    Ok(())
}
const STATIONS: [Row; 3] = [
    Row::new(u64::MAX, &["North", "9007199254740993"]),
    Row::new(2, &["West", "9007199254740992"]),
    Row::new(3, &["East", "12"]),
];
fn stations(model: &Table<'_>) -> Widget {
    Widget::table(u64::MAX, "Stations", &["Station", "Bytes"], model)
}
fn edit(
    key: u64,
    label: &'static str,
    status: Status,
    change: impl Fn(&str) + Send + Sync + 'static,
) -> impl IntoView {
    let field = move |value: &str| Arc::new(Widget::editor(key, label, &TextInput::single(value)));
    let snapshot = RwSignal::new(field(""));
    let action = Callback::new(move |event: ControlEvent| {
        snapshot.set(field(&event.text));
        change(&event.text);
        status.record(Ok(()));
    });
    view! {<label>{label}<Control view=snapshot on_action=action/></label>}
}
fn board(status: Status) -> Result<AnyView, ControlError> {
    let table = Table::new(&STATIONS[..2])?;
    let snapshot = RwSignal::new(Arc::new(stations(&table)));
    let model = StoredValue::new(table);
    let update = move || snapshot.set(Arc::new(model.with_value(stations)));
    let open = RwSignal::new(false);
    let title = RwSignal::new("");
    let action = Callback::new(move |event: ControlEvent| {
        let outcome = model.try_update_value(|table| match event.intent {
            Intent::Choose(key) if table.select(key) => {
                title.set(
                    table
                        .selected_row()
                        .ok_or(ControlError::InvalidValue)?
                        .cells[0],
                );
                open.set(true);
                Ok(())
            }
            Intent::Sort(i) if table.ordering() == Some((i, Order::Ascending)) => {
                table.sort(i, Order::Descending)
            }
            Intent::Sort(i) => table.sort(i, Order::Ascending),
            _ => Err(ControlError::InvalidValue),
        });
        if let Some(result) = outcome {
            update();
            status.record(result)
        }
    });
    let insert = move |_| {
        if let Some(result) = model.try_update_value(|table| table.refresh(&STATIONS)) {
            update();
            status.record(result)
        }
    };
    let notes = edit(101, "Notes", status, |_| {});
    let search = edit(102, "Filter stations", status, move |s| {
        model.update_value(|table| table.filter(s));
        update()
    });
    let metric = Signal::derive(move || {
        Arc::new(Widget::formatted_metric(
            103,
            "Updates",
            format!("{} updates", status.ticks.get()),
        ))
    });
    let close = move || open.set(false);
    Ok(view! {<section class="board" id="board">
    <div>{notes}{search}<button id="insert" on:click=insert>"Insert East"</button></div>
    <Control view=snapshot on_action=action/>
    <Control view=metric on_action=Callback::new(|_|{})/>
    <Modal open=open title="Details".to_owned() on_dismiss=Callback::new(move|_|close())>
    <h2>{move||title.get()}</h2><button on:click=move|_|close()>"Close"</button>
    </Modal></section>}
    .into_any())
}

fn virtual_grid(status: Status) -> Result<AnyView, ControlError> {
    let mut grid = Grid::new(&stations_for_grid(false, false), &[200., 120.])?;
    grid.scroll(0, 320., 32.);
    let snapshot = RwSignal::new(Arc::new(Widget::grid(104, "Live stations", &grid)));
    let buttons = RwSignal::new(Arc::new(Widget::grid_controls(105, "Viewport", &grid)));
    let model = StoredValue::new(grid);
    let reversed = StoredValue::new(false);
    let filtered = StoredValue::new(false);
    let apply = move |intent| {
        let result = model.try_update_value(|g| {
            match intent {
                Some(intent) => g.apply(intent)?,
                None => g.refresh(&stations_for_grid(
                    reversed.get_value(),
                    filtered.get_value(),
                ))?,
            }
            snapshot.set(Arc::new(Widget::grid(104, "Live stations", g)));
            buttons.set(Arc::new(Widget::grid_controls(105, "Viewport", g)));
            Ok(())
        });
        if let Some(outcome) = result {
            status.record(outcome)
        }
    };
    let action = Callback::new(move |event: ControlEvent| apply(Some(event.intent)));
    Ok(view!{<h2>"100,000 stations"</h2><button id="scroll" on:click=move|_|apply(Some(Intent::Scroll(10)))>"Next page"</button>
 <button id="reverse" on:click=move|_|{reversed.update_value(|value|*value = !*value);apply(None)}>"Reverse rows"</button>
 <button id="filter-grid" on:click=move|_|{filtered.update_value(|value|*value = !*value);apply(None)}>"Toggle odd keys"</button>
 <section class="board"><div id="virtual"><Control view=snapshot on_action=action/></div>
 <Control view=buttons on_action=action/></section>}.into_any())
}

fn stations_for_grid(reversed: bool, filtered: bool) -> Vec<Row<'static>> {
    let mut rows: Vec<_> = (1..=100_000)
        .filter(|key| !filtered || key % 2 == 1)
        .map(|key| Row::new(key, &["North", "Online"]))
        .collect();
    if reversed {
        rows.reverse()
    }
    rows
}
