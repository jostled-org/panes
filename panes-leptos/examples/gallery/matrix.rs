use leptos::prelude::*;
use panes::Rect;
use panes_leptos::{Measure, Viewport, VirtualGridView};
use panes_widgets::{
    GridEvent, GridFrame, GridHit, GridLabel, GridLayout, VirtualGrid, VirtualGridError,
};
use std::sync::Arc;

const KEYS: [u64; 3] = [
    9_007_199_254_740_993,
    9_007_199_254_740_994,
    9_007_199_254_740_995,
];

fn snapshot(grid: &VirtualGrid) -> Arc<GridFrame> {
    Arc::new(grid.view().frame(82, "Keyed comparison", |hit| match hit {
        GridHit::RowHeader(key) | GridHit::ColumnHeader(key) => {
            Some(GridLabel::new((key - KEYS[0] + 1).to_string()))
        }
        GridHit::Cell(key) if key.row == key.column => Some(GridLabel::new("●")),
        GridHit::Cell(_) => None,
    }))
}
#[derive(Clone, Copy)]
struct Matrix {
    model: StoredValue<VirtualGrid>,
    frame: RwSignal<Arc<GridFrame>>,
    error: RwSignal<String>,
}
impl Matrix {
    fn change(self, apply: impl FnOnce(&mut VirtualGrid) -> Result<(), VirtualGridError>) {
        self.model.update_value(|grid| match apply(grid) {
            Ok(()) => self.frame.set(snapshot(grid)),
            Err(error) => self.error.set(error.to_string()),
        });
    }
    fn order(self, keys: &[u64]) {
        self.change(|grid| grid.refresh(keys, keys).map(drop));
    }
    fn resize(self, viewport: Viewport) {
        let bounds = Rect {
            x: 0.,
            y: 0.,
            w: viewport.width,
            h: viewport.height,
        };
        self.change(|grid| {
            grid.set_layout(GridLayout {
                bounds,
                ..grid.layout()
            })
        });
    }
    fn input(self, event: GridEvent) {
        self.change(|grid| match grid.apply(event.action) {
            Some(key) => grid.select(Some(key)),
            None => Ok(()),
        });
    }
}

pub fn gallery(error: RwSignal<String>) -> AnyView {
    let layout = GridLayout {
        bounds: Rect::default(),
        row_height: 32.,
        column_width: 56.,
        row_header_width: 56.,
        column_header_height: 32.,
    };
    let grid = match VirtualGrid::new(&KEYS, &KEYS, layout) {
        Ok(grid) => grid,
        Err(reason) => return view! {<p>{reason.to_string()}</p>}.into_any(),
    };
    let matrix = Matrix {
        frame: RwSignal::new(snapshot(&grid)),
        model: StoredValue::new(grid),
        error,
    };
    view!{
        <h2>"Keyed comparison"</h2>
        <div class="actions">
            <button id="matrix-reverse" on:click=move|_|matrix.order(&[KEYS[2],KEYS[1],KEYS[0]])>"Reverse axes"</button>
            <button id="matrix-remove" on:click=move|_|matrix.order(&KEYS[1..])>"Remove first key"</button>
            <button on:click=move|_|matrix.order(&KEYS)>"Restore order"</button>
        </div>
        <div style="height:128px;max-width:224px;text-align:center;--grid-header:var(--pl-grid)">
            <Measure on_resize=Callback::new(move|viewport|matrix.resize(viewport))>
                <VirtualGridView frame=matrix.frame.into() on_action=Callback::new(move|event|matrix.input(event))/>
            </Measure>
        </div>
    }.into_any()
}
