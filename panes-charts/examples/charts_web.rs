#![cfg(target_arch = "wasm32")]
#[path = "shared/gallery.rs"]
pub mod gallery;
#[path = "shared/mixed.rs"]
pub mod mixed;
use panes::{Layout, Rect};
use panes_charts::*;
use wasm_bindgen::prelude::*;

fn error(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

#[wasm_bindgen]
#[derive(Default)]
pub struct Board {
    app: gallery::Dashboard,
    scenes: Vec<Scene>,
    dashboard_scene: Option<Scene>,
    inspection: Inspection,
    active: usize,
}
#[wasm_bindgen]
impl Board {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }
    pub fn style(&self) -> Result<String, JsValue> {
        let mut css = panes_css::emit(&Layout::row(["filter", "plot", "metric"]).map_err(error)?);
        css.push_str(&panes_css::emit(&Layout::row(["sample"]).map_err(error)?));
        css.push_str(panes_widgets::WIDGET_CSS);
        Ok(css)
    }
    pub fn dashboard(&mut self, width: f32, wasm: bool) -> Result<String, JsValue> {
        let mixed = mixed::Mixed::new(&self.app, width, 164., 0).map_err(error)?;
        let html = mixed.web(width, 164., wasm).map_err(error)?;
        self.dashboard_scene = Some(mixed.scene);
        Ok(html)
    }
    pub fn render(&mut self, width: f32, wasm: bool) -> Result<String, JsValue> {
        let r = Rect {
            x: 23.,
            y: 17.,
            w: width,
            h: 184.,
        };
        self.scenes = self.app.gallery(r).map_err(error)?;
        let layout = Layout::row(["sample"]).map_err(error)?;
        let resolved = layout.resolve(width, r.h).map_err(error)?;
        let mut html = String::new();
        for (i, scene) in self.scenes.iter().enumerate() {
            let content = match wasm {
                true => render_wasm(&resolved, |_| Some(scene.svg())),
                false => render_css(&layout, |_| Some(scene.svg())),
            };
            html.push_str(&format!("<article data-chart=\"{i}\">{content}</article>"));
        }
        Ok(html)
    }
    pub fn inspect(
        &mut self,
        index: usize,
        action: &str,
        x: f32,
        y: f32,
    ) -> Result<String, JsValue> {
        let scene = match index {
            10 => self.dashboard_scene.as_ref(),
            _ => self.scenes.get(index),
        }
        .ok_or_else(|| error("Missing chart"))?;
        if self.active != index {
            self.inspection = Inspection::default();
            self.active = index;
        }
        let p = Point::new(
            scene.bounds.x + x * scene.bounds.w,
            scene.bounds.y + y * scene.bounds.h,
        );
        let input = match action {
            "next" => Input::Next,
            "previous" => Input::Previous,
            "select" => Input::Activate,
            "pointer" => Input::Pointer(p),
            "touch" => Input::Touch(p),
            "hover" => Input::Hover(p),
            "clear" => Input::Escape,
            _ => return Err(error("Unsupported event")),
        };
        let target = self.inspection.route(scene, input);
        if input == Input::Escape {
            self.app.selected = None;
            self.command("clear", 0., 0.)?;
            return Ok(String::new());
        }
        let hit = match target {
            Some(t) => t,
            None if matches!(input, Input::Touch(_) | Input::Pointer(_) | Input::Hover(_))
                && matches!(index, 0 | 1 | 4 | 10) =>
            {
                scene
                    .nearest(1, scene.x_value(p.x))
                    .ok_or_else(|| error("No samples"))?
            }
            _ => return Ok(String::new()),
        };
        if !matches!(input, Input::Hover(_)) {
            self.app.selected = Some(hit.id)
        }
        let mut view = self.app.view().map_err(error)?;
        if matches!(index, 0 | 1 | 4 | 10) {
            view.apply(Command::Cursor(Some(hit.x))).map_err(error)?;
        }
        self.app.window = Some(view);
        Ok(hit.description.to_string())
    }
    pub fn command(&mut self, name: &str, a: f64, b: f64) -> Result<(), JsValue> {
        let mut view = self.app.view().map_err(error)?;
        let cmd = match name {
            "theme" => {
                self.app.light = !self.app.light;
                return Ok(());
            }
            "filter" => {
                self.app.filtered = !self.app.filtered;
                return Ok(());
            }
            "append" => return self.app.append().map_err(error),
            "preset" => Command::Preset(a),
            "reset" => Command::Reset,
            "latest" => Command::Latest,
            "absolute" => Command::Absolute(Domain::new(a, b).map_err(error)?),
            "zoom" => Command::Zoom {
                center: view.range().at(0.5),
                factor: a,
            },
            "pan" => Command::Pan(a),
            "clear" => Command::Cursor(None),
            "start" => Command::Adjust(Handle::Start, a),
            "end" => Command::Adjust(Handle::End, a),
            "drag" => {
                let scene = self
                    .scenes
                    .get(9)
                    .ok_or_else(|| error("Missing selector"))?;
                let pos = |u: f64| scene.bounds.x + u as f32 * scene.bounds.w;
                let point = |u| Point::new(pos(u), scene.plot.center().1);
                scene
                    .range_drag(point(a), point(b))
                    .ok_or_else(|| error("Selection outside range"))?
            }
            _ => return Err(error("Unknown command")),
        };
        view.apply(cmd).map_err(error)?;
        self.app.window = Some(view);
        Ok(())
    }
    pub fn range(&self) -> Result<Vec<f64>, JsValue> {
        let v = self.app.view().map_err(error)?;
        Ok(vec![
            v.range().start(),
            v.range().end(),
            f64::from(v.mode() == Mode::Live),
        ])
    }
}
