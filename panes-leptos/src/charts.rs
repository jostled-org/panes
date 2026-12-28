use crate::{Measure, Viewport, canvas, vector};
use leptos::{html, prelude::*};
use panes_charts::{Command, Handle, Input, Inspection, Item, Point, Scene, Theme, Value};
use std::sync::Arc;
use web_sys::{KeyboardEvent, PointerEvent};

pub type Presentation = Signal<Arc<Scene>>;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Svg,
    Canvas,
}
#[derive(Debug, PartialEq)]
pub enum ChartEvent {
    Inspect {
        item: Item,
        x: f64,
        value: Value,
        anchor: Point,
        input: Input,
        description: Box<str>,
    },
    Navigate(Command),
    Clear,
    Failure(String),
}
pub(crate) fn color([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}
pub fn theme_style(t: Theme) -> String {
    format!(
        "--pl-bg:{};--pl-ink:{};--pl-grid:{};--pl-accent:{};--pl-alert:{}",
        color(t.background),
        color(t.text),
        color(t.grid),
        color(t.emphasis),
        color(t.alert)
    )
}
#[derive(Clone, Copy)]
struct Routing {
    scene: Presentation,
    interaction: StoredValue<Inspection>,
    drag: StoredValue<Option<(i32, Point)>>,
    node: NodeRef<html::Div>,
    send: Callback<ChartEvent>,
    reading: RwSignal<Option<Item>>,
}
impl Routing {
    fn inspect(self, input: Input) {
        let scene = match self.scene.try_get_untracked() {
            Some(s) => s,
            None => return,
        };
        let mut state = self.interaction.get_value();
        let target = state.route(&scene, input);
        self.interaction.set_value(state);
        if input == Input::Escape {
            self.reading.set(None);
            self.send.run(ChartEvent::Clear);
            return;
        }
        if let Some(t) = target {
            self.reading.set(Some(t.id));
            self.send.run(ChartEvent::Inspect {
                item: t.id,
                x: t.x,
                value: t.value,
                anchor: t.anchor,
                input,
                description: t.description.clone(),
            });
        }
    }
    fn point(self, event: &PointerEvent) -> Option<Point> {
        let r = self.node.get_untracked()?.get_bounding_client_rect();
        if r.width() <= 0. || r.height() <= 0. {
            return None;
        }
        let area = self.scene.get_untracked().bounds;
        let u = (f64::from(event.client_x()) - r.left()) / r.width();
        let v = (f64::from(event.client_y()) - r.top()) / r.height();
        Some(Point::new(
            area.x + area.w * u as f32,
            area.y + area.h * v as f32,
        ))
    }
    fn begin(self, event: PointerEvent) {
        if !event.is_primary() || event.button() != 0 {
            return;
        }
        if let (Some(element), Some(p)) = (self.node.get_untracked(), self.point(&event)) {
            let _ = element.focus();
            let _ = element.set_pointer_capture(event.pointer_id());
            self.drag.set_value(Some((event.pointer_id(), p)))
        }
    }
    fn cancel(self) {
        let drag = self.drag.get_value();
        self.drag.set_value(None);
        if let (Some(node), Some((id, _))) = (self.node.get_untracked(), drag) {
            let _ = node.release_pointer_capture(id);
        }
    }
    fn finish(self, event: PointerEvent) {
        let (id, start) = match self.drag.get_value() {
            Some(d) => d,
            None => return,
        };
        if id != event.pointer_id() {
            return;
        }
        self.cancel();
        let p = match self.point(&event) {
            Some(p) => p,
            None => return,
        };
        let scene = self.scene.get_untracked();
        if let Some(command) = scene
            .range_drag(start, p)
            .filter(|_| (p.x - start.x).abs() > 1.)
        {
            self.send.run(ChartEvent::Navigate(command));
            return;
        }
        self.inspect(match event.pointer_type().as_str() {
            "touch" => Input::Touch(p),
            _ => Input::Pointer(p),
        })
    }
    fn hover(self, event: PointerEvent) {
        if self.drag.get_value().is_some() || event.pointer_type() == "touch" {
            return;
        }
        if let Some(p) = self.point(&event) {
            self.inspect(Input::Hover(p))
        }
    }
    fn adjust(self, input: Input, e: KeyboardEvent, step: f64) {
        let delta = match input == Input::Next {
            true => step,
            false => -step,
        };
        let which = match (e.shift_key(), e.alt_key()) {
            (true, _) => Handle::Start,
            (_, true) => Handle::End,
            _ => Handle::Both,
        };
        self.send
            .run(ChartEvent::Navigate(Command::Adjust(which, delta)));
    }
    fn key(self, e: KeyboardEvent, step: f64) {
        let input = match e.key().as_str() {
            "ArrowLeft" | "ArrowUp" => Input::Previous,
            "ArrowRight" | "ArrowDown" => Input::Next,
            "Enter" | " " => Input::Activate,
            "Escape" => Input::Escape,
            _ => return,
        };
        e.prevent_default();
        let selector = self
            .scene
            .with_untracked(|s| s.find(Item::Handle(Handle::Start)).is_some());
        if selector
            && matches!(input, Input::Previous | Input::Next)
            && matches!(e.key().as_str(), "ArrowLeft" | "ArrowRight")
        {
            self.adjust(input, e, step);
            return;
        }
        self.inspect(input)
    }
}

#[component]
pub fn ChartView(
    #[prop(into)] scene: Presentation,
    surface: Surface,
    on_event: Callback<ChartEvent>,
    #[prop(default = 1.)] step: f64,
    #[prop(optional)] on_resize: Option<Callback<Viewport>>,
) -> impl IntoView {
    let viewport = RwSignal::new(Viewport::default());
    let node = NodeRef::<html::Div>::new();
    let reading = RwSignal::new(None);
    let routing = Routing {
        scene,
        node,
        drag: StoredValue::new(None),
        interaction: StoredValue::new(Inspection::default()),
        send: on_event,
        reading,
    };
    on_cleanup(move || routing.cancel());
    let resize = Callback::new(move |size| {
        viewport.set(size);
        if let Some(callback) = on_resize {
            callback.run(size)
        }
    });
    let content = match surface {
        Surface::Svg => vector::vector(scene),
        Surface::Canvas => canvas::bitmap(scene, viewport, on_event),
    };
    view! {
    <Measure on_resize=resize>
    <div class="pl-chart" role="group" tabindex="0" node_ref=node
    aria-label=move||scene.with(|s|s.summary.to_string())
    on:keydown=move|e|routing.key(e,step)
    on:pointerdown=move|e|routing.begin(e)
    on:pointerup=move|e|routing.finish(e)
    on:pointermove=move|e|routing.hover(e)
    on:pointercancel=move|_|routing.cancel()
    on:blur=move|_|routing.inspect(Input::Blur)>
    {content}
    <output style="position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)" aria-live="polite">{move||scene.with(|s|reading.get().and_then(|id|s.find(id)).map(|t|t.description.to_string()))}</output>
    </div>
    </Measure>}
}
