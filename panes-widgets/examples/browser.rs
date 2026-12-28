#![cfg(target_arch = "wasm32")]

#[path = "shared/catalog.rs"]
mod catalog;
#[path = "shared/dashboard.rs"]
mod dashboard;

use dashboard::Dashboard;
use panes_widgets::{Direction, Input, Kind};
use wasm_bindgen::prelude::*;

fn error(reason: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&reason.to_string())
}

/// DOM nodes keep the stable keys. Only the Rust model makes navigation decisions.
#[wasm_bindgen]
pub struct Stations(Dashboard);

#[wasm_bindgen]
impl Stations {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Stations, JsValue> {
        Ok(Self(Dashboard::new().map_err(error)?))
    }
    pub fn resize(&mut self, width: f32, height: f32, scale: f32) -> Result<(), JsValue> {
        self.0.resize(width, height, scale).map_err(error)
    }
    pub fn filter(&mut self, value: &str) -> Result<(), JsValue> {
        self.0.filter(value).map_err(error)
    }
    pub fn update(&mut self) -> Result<(), JsValue> {
        self.0.update().map_err(error)
    }
    pub fn event(&mut self, command: &str, key: u32) -> Result<Option<u32>, JsValue> {
        let input = match command {
            "next" => Input::Next,
            "previous" => Input::Previous,
            "down" => Input::Move(Direction::Down),
            "up" => Input::Move(Direction::Up),
            "activate" => Input::Activate,
            "dismiss" => Input::Escape,
            "blur" => Input::Blur,
            "focus" => Input::Focus(key.into()),
            "pointer" | "touch" => self.press(key, command)?,
            _ => return Err(error("unknown command")),
        };
        self.0
            .send(input)
            .map(|key| key.map(|k| k as u32))
            .map_err(error)
    }
    pub fn current(&self) -> Option<u32> {
        self.0.current().map(|key| key as u32)
    }
    pub fn name(&self) -> Option<String> {
        self.0.focused_label().map(String::from)
    }
    pub fn active(&self) -> Option<u32> {
        self.0.active().map(|key| key as u32)
    }
    pub fn metric(&self) -> String {
        self.0.metric().into()
    }
    pub fn keys(&self) -> Vec<u32> {
        self.0
            .nodes()
            .iter()
            .filter(|n| n.kind == Kind::Row)
            .map(|n| n.key as u32)
            .collect()
    }
    pub fn label(&self, key: u32) -> Option<String> {
        self.0.label(key.into()).map(String::from)
    }
    pub fn reading(&self, key: u32) -> Option<String> {
        self.0
            .nodes()
            .iter()
            .find(|n| n.key == u64::from(key))
            .and_then(|n| n.value().map(String::from))
    }
}

impl Stations {
    fn press(&self, key: u32, command: &str) -> Result<Input, JsValue> {
        let node = self
            .0
            .nodes()
            .iter()
            .find(|n| n.key == u64::from(key))
            .ok_or_else(|| error("missing target"))?;
        let (pointer_x, pointer_y) = node.bounds.center();
        match command {
            "touch" => Ok(Input::Touch(pointer_x, pointer_y)),
            _ => Ok(Input::Pointer(pointer_x, pointer_y)),
        }
    }
}

#[wasm_bindgen]
pub fn samples(next: bool) -> Result<Vec<JsValue>, JsValue> {
    let entries = catalog::samples(next).map_err(error)?;
    Ok(entries
        .into_iter()
        .flat_map(|entry| {
            [
                JsValue::from_str(entry.name),
                JsValue::from_str(&entry.value),
            ]
        })
        .collect())
}
