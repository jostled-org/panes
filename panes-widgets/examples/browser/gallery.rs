use super::{catalog, error, widgets};
use panes::Layout;
use panes_widgets::{Widget, render_css, render_wasm};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Gallery {
    model: widgets::Showcase,
    views: Vec<Widget>,
    layout: Layout,
}

#[wasm_bindgen]
impl Gallery {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Gallery, JsValue> {
        let model = widgets::Showcase::new().map_err(error)?;
        let views = model.views().map_err(error)?;
        let layout = Layout::row(["control"]).map_err(error)?;
        Ok(Self {
            model,
            views,
            layout,
        })
    }
    pub fn names(&self) -> Result<Vec<JsValue>, JsValue> {
        Ok(catalog::samples(false)
            .map_err(error)?
            .iter()
            .map(|entry| JsValue::from_str(entry.name))
            .collect())
    }
    pub fn styles(&self) -> String {
        render_css(&self.layout, |_| None).0
    }
    pub fn markup(&self, key: u32, width: f32, positioned: bool) -> Result<String, JsValue> {
        let view = self.view(key)?;
        if !positioned {
            return Ok(render_css(&self.layout, |_| Some(view)).1);
        }
        let height = (view.rows().len() as f32 * 44.).max(72.);
        let resolved = self.layout.resolve(width, height).map_err(error)?;
        Ok(render_wasm(&resolved, |_| Some(view)))
    }
    pub fn grid_action(&mut self, column: Option<usize>, delta: i32) -> Result<(), JsValue> {
        let intent = match column {
            Some(i) => panes_widgets::Intent::ResizeColumn(i, delta),
            None => panes_widgets::Intent::Scroll(delta as isize),
        };
        self.model.apply(34, intent, "").map_err(error)?;
        self.views = self.model.views().map_err(error)?;
        Ok(())
    }
    pub fn send(&mut self, key: u32, index: usize, value: &str) -> Result<String, JsValue> {
        let intent = self
            .view(key)?
            .web_action(index, value)
            .map_err(error)?
            .ok_or_else(|| error("Inactive control"))?;
        self.model.apply(key.into(), intent, value).map_err(error)?;
        self.views = self.model.views().map_err(error)?;
        Ok(format!("{intent:?}"))
    }
}
impl Gallery {
    fn view(&self, key: u32) -> Result<&Widget, JsValue> {
        self.views
            .iter()
            .find(|item| item.key == u64::from(key))
            .ok_or_else(|| error("Unknown widget"))
    }
}
