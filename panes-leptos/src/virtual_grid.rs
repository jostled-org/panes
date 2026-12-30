use crate::keyboard;
use leptos::prelude::*;
use panes_widgets::{
    Composite, GRID_VIEWPORT_STYLE, GridAction, GridEvent, GridFrame, GridHit, GridTile,
};
use std::sync::Arc;
use web_sys::{KeyboardEvent, WheelEvent};

type Frame = Signal<Arc<GridFrame>>;

/// A single tab stop with keyed visible rows and cells. The host owns bounds
/// and applies the returned actions to its VirtualGrid before publishing a frame.
#[component]
pub fn VirtualGridView(
    frame: Signal<Arc<GridFrame>>,
    on_action: Callback<GridEvent>,
) -> impl IntoView {
    let rows = move || {
        frame.with(|grid| {
            grid.lines
                .iter()
                .map(|line| (grid.key, line.key))
                .collect::<Vec<_>>()
        })
    };
    let node = NodeRef::<leptos::html::Div>::new();
    view! {
        <div role="grid" tabindex="0" style=GRID_VIEWPORT_STYLE node_ref=node
            data-virtual-grid=move||frame.with(|grid|grid.key.to_string())
            aria-label=move||frame.with(|grid|grid.name.to_string())
            aria-rowcount=move||frame.with(|grid|grid.row_count)
            aria-colcount=move||frame.with(|grid|grid.column_count)
            aria-activedescendant=move||frame.with(|grid|grid.active_id())
            on:click=move|_|{if let Some(root)=node.get_untracked(){let _=root.focus();}}
            on:keydown=move|event|handle_key(frame,on_action,event)
            on:wheel=move|event|wheel(frame,on_action,event)>
            <ForEnumerate each=rows key=|key|*key children=move|index,_|row(frame,index,on_action)/>
        </div>
    }
}

fn row(frame: Frame, index: ReadSignal<usize>, send: Callback<GridEvent>) -> impl IntoView {
    let cells = move || {
        frame.with(|grid| {
            grid.lines
                .get(index.get())
                .into_iter()
                .flat_map(|line| line.tiles.iter().map(|tile| tile.item.hit))
                .collect::<Vec<_>>()
        })
    };
    view! {
        <div role="row" aria-rowindex=move||frame.with(|grid|grid.lines.get(index.get()).map(|line|line.index))>
            <ForEnumerate each=cells key=|hit|*hit children=move|column,hit|{
                tile_view(Slot{frame,row:index,column},hit,send)
            }/>
        </div>
    }
}

#[derive(Clone, Copy)]
struct Slot {
    frame: Frame,
    row: ReadSignal<usize>,
    column: ReadSignal<usize>,
}
impl Slot {
    fn read<T>(self, read: impl FnOnce(&GridFrame, &GridTile) -> T) -> Option<T> {
        self.frame.with(|grid| {
            let tile = grid
                .lines
                .get(self.row.get())?
                .tiles
                .get(self.column.get())?;
            Some(read(grid, tile))
        })
    }
}

fn tile_view(slot: Slot, hit: GridHit, send: Callback<GridEvent>) -> impl IntoView {
    let cell = hit.cell();
    let instance = slot.frame.with_untracked(|grid| grid.key);
    view! {
        <div role=hit.role() id=cell.map(|key|key.element_id(instance))
            data-row=cell.map(|key|key.row.to_string())
            data-column=cell.map(|key|key.column.to_string())
            aria-colindex=move||slot.read(GridFrame::column_index)
            aria-selected=move||cell.and_then(|_|slot.read(|_,tile|tile.selected.to_string()))
            aria-label=move||slot.read(|_,tile|tile.label.name().to_string())
            style=move||slot.read(GridFrame::tile_style)
            on:click=move|_|{
                if let Some(key)=cell{send.run(GridEvent{key:instance,action:GridAction::Activate(key)});}
            }>
            {move||slot.read(|_,tile|tile.label.text.to_string())}
        </div>
    }
}

fn handle_key(frame: Frame, send: Callback<GridEvent>, event: KeyboardEvent) {
    if keyboard::editing(&event) {
        return;
    }
    let action = match event.key().as_str() {
        "Enter" | " " if !event.ctrl_key() => {
            frame.with_untracked(|grid| grid.active.map(GridAction::Activate))
        }
        _ => keyboard::movement(&event, Composite::Grid).map(GridAction::Navigate),
    };
    if let Some(action) = action {
        event.prevent_default();
        event.stop_propagation();
        send.run(frame.with_untracked(|grid| grid.event(action)));
    }
}
fn wheel(frame: Frame, send: Callback<GridEvent>, event: WheelEvent) {
    if event.ctrl_key() || event.default_prevented() {
        return;
    }
    let action = GridAction::Scroll {
        rows: step(event.delta_y()),
        columns: step(event.delta_x()),
    };
    event.prevent_default();
    send.run(frame.with_untracked(|grid| grid.event(action)));
}
fn step(delta: f64) -> isize {
    match delta {
        0. => 0,
        _ => delta.signum() as isize,
    }
}
