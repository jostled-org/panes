use super::error;
use panes::{Layout, Rect};
use panes_widgets::{
    CellKey, Direction, GridAction, GridHit, GridLabel, GridLayout, Motion, VirtualGrid,
};
use wasm_bindgen::prelude::*;

const BASE: u64 = 9_007_199_254_740_993;
#[wasm_bindgen]
pub struct Matrix {
    grid: VirtualGrid,
    layout: Layout,
}

#[wasm_bindgen]
impl Matrix {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Matrix, JsValue> {
        let keys: Box<[_]> = (BASE..BASE + 50_000).collect();
        let layout = GridLayout {
            bounds: Rect::default(),
            column_width: 80.,
            row_height: 28.,
            row_header_width: 80.,
            column_header_height: 28.,
        };
        let mut grid = VirtualGrid::new(&keys, &keys, layout).map_err(error)?;
        grid.scroll_to(100, 900);
        Ok(Self {
            grid,
            layout: Layout::row(["matrix"]).map_err(error)?,
        })
    }
    pub fn markup(&mut self, width: f32, height: f32, positioned: bool) -> Result<String, JsValue> {
        if !positioned {
            self.resize(Rect {
                x: 0.,
                y: 0.,
                w: width,
                h: height,
            })?;
            return Ok(panes_css::render_html(&self.layout, |_| {
                Some(self.fragment())
            }));
        }
        let resolved = self.layout.resolve(width, height).map_err(error)?;
        let panel = resolved
            .panels()
            .next()
            .ok_or_else(|| error("Missing matrix panel"))?;
        self.resize(*panel.rect)?;
        Ok(panes_wasm::render_html(&resolved, |_| {
            Some(self.fragment())
        }))
    }
    pub fn activate(&mut self, row: u64, column: u64) -> Result<(), JsValue> {
        if let Some(key) = self
            .grid
            .apply(GridAction::Activate(CellKey { row, column }))
        {
            self.grid.select(Some(key)).map_err(error)?;
        }
        Ok(())
    }
    pub fn scroll(&mut self, rows: i32, columns: i32) {
        self.grid.scroll_by(rows as isize, columns as isize);
    }
    pub fn reorder(&mut self, reversed: bool) -> Result<(), JsValue> {
        let mut keys: Box<[_]> = (BASE..BASE + 50_000).collect();
        if reversed {
            keys.reverse();
        }
        self.grid.refresh(&keys, &keys).map(drop).map_err(error)
    }
    pub fn navigate(&mut self, key: &str) -> Result<(), JsValue> {
        let motion = match key {
            "ArrowLeft" => Motion::Step(Direction::Left),
            "ArrowRight" => Motion::Step(Direction::Right),
            "ArrowUp" => Motion::Step(Direction::Up),
            "ArrowDown" => Motion::Step(Direction::Down),
            "PageUp" => Motion::PageUp,
            "PageDown" => Motion::PageDown,
            "First" => Motion::First,
            "Last" => Motion::Last,
            "Home" => Motion::Home,
            "End" => Motion::End,
            _ => return Err(error("Unknown navigation key")),
        };
        self.grid.navigate(motion);
        Ok(())
    }
}
impl Matrix {
    fn resize(&mut self, bounds: Rect) -> Result<(), JsValue> {
        self.grid
            .set_layout(GridLayout {
                bounds,
                ..self.grid.layout()
            })
            .map_err(error)
    }
    fn fragment(&self) -> String {
        self.grid
            .view()
            .frame(82, "Sparse comparison", |hit| match hit {
                GridHit::RowHeader(key) => Some(GridLabel::new(format!("R{}", key - BASE))),
                GridHit::ColumnHeader(key) => Some(GridLabel::new(format!("C{}", key - BASE))),
                GridHit::Cell(key) if (key.row - BASE + 800) % 50_000 == key.column - BASE => {
                    Some(GridLabel::new("●"))
                }
                GridHit::Cell(_) => None,
            })
            .html()
    }
}
