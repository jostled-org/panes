use crate::{stream, telemetry::Dashboard};
use leptos::prelude::*;
use panes::Rect;
use panes_charts::{ChartError, Command, DefaultLabels, Input, Item, Scene, Window};
use panes_leptos::{ChartEvent, ChartView, Surface, Viewport};
use std::sync::Arc;

#[derive(Clone, Copy)]
struct Board {
    model: RwSignal<Dashboard>,
    inspect: RwSignal<Option<(RwSignal<Arc<Scene>>, Item)>>,
    ticks: RwSignal<u32>,
    error: RwSignal<String>,
}
impl Board {
    fn readout(self) -> String {
        self.inspect
            .get()
            .and_then(|(scene, id)| scene.with(|s| s.find(id).map(|t| t.description.to_string())))
            .into_iter()
            .collect()
    }
    fn correct(self) {
        if let Some((_, Item::Sample(1, time))) = self.inspect.get_untracked() {
            self.model
                .update(|m| m.correction = Some(panes_charts::Sample::new(time, 93.)));
        }
    }
    fn record(self, result: Result<(), ChartError>) {
        self.error.set(match result {
            Ok(()) => String::new(),
            Err(e) => e.to_string(),
        });
    }
    fn navigate(self, command: Command) {
        let result = self.model.try_update(|model| {
            let mut window = model.view()?;
            window.apply(command)?;
            model.window = Some(window);
            Ok(())
        });
        if let Some(result) = result {
            self.record(result)
        }
    }
    fn inspect_item(self, plot: usize, target: Item, coordinate: f64, gesture: Input) {
        if matches!(plot, 0 | 1 | 4) {
            self.navigate(Command::Cursor(Some(coordinate)))
        }
        if matches!(
            gesture,
            Input::Pointer(_) | Input::Touch(_) | Input::Activate
        ) {
            self.model.update(|m| m.selected = Some(target));
        }
    }
    fn receive(self, index: usize, scene: RwSignal<Arc<Scene>>, event: ChartEvent) {
        let hover = matches!(
            event,
            ChartEvent::Inspect {
                input: Input::Hover(_),
                ..
            }
        );
        match event {
            ChartEvent::Failure(e) => {
                self.error.set(e);
                return;
            }
            ChartEvent::Inspect { item, x, input, .. } => {
                self.inspect.set(Some((scene, item)));
                self.inspect_item(index, item, x, input);
            }
            ChartEvent::Clear => {
                self.inspect.set(None);
                self.model.update(|m| m.selected = None);
                self.navigate(Command::Cursor(None));
            }
            ChartEvent::Navigate(command) => self.navigate(command),
        }
        if !hover {
            self.ticks.update(|n| *n += 1);
        }
    }
    fn resolve(self, index: usize, bounds: Rect) -> Result<Scene, ChartError> {
        self.model
            .with(|model| model.with_charts(|charts| charts[index].resolve(bounds, &DefaultLabels)))
    }
    fn plot(self, index: usize, surface: Surface, initial: Arc<Scene>) -> impl IntoView {
        let scene = RwSignal::new(initial);
        let size = RwSignal::new(Viewport::default());
        let resize = Callback::new(move |v| size.set(v));
        let action = Callback::new(move |event| self.receive(index, scene, event));
        Effect::new(move |_| {
            let v = size.get();
            if v.width <= 0. || v.height <= 0. {
                return;
            }
            let bounds = Rect {
                x: 23.,
                y: 17.,
                w: v.width,
                h: v.height,
            };
            match self.resolve(index, bounds) {
                Ok(next) => scene.set(Arc::new(next)),
                Err(e) => self.error.set(e.to_string()),
            }
        });
        view! {<article class:wide=matches!(index,0|9) data-chart=index+1>
        <ChartView scene=scene on_resize=resize surface=surface on_event=action/></article>}
    }
    fn range(self) -> String {
        match self.model.with(Dashboard::view) {
            Ok(window) => describe(window),
            Err(e) => e.to_string(),
        }
    }
}
fn describe(window: Window) -> String {
    let range = window.range();
    let coverage = match window.covered() {
        true => "",
        false => " · outside retained history",
    };
    format!(
        "{:?}  {:.1} – {:.1}{coverage}",
        window.mode(),
        range.start(),
        range.end()
    )
}
pub fn gallery(light: RwSignal<bool>, ticks: RwSignal<u32>, error: RwSignal<String>) -> AnyView {
    let board = Board {
        model: RwSignal::new(Dashboard::default()),
        inspect: RwSignal::new(None),
        ticks,
        error,
    };
    match build(board, light) {
        Ok(view) => view,
        Err(e) => {
            error.set(e.to_string());
            ().into_any()
        }
    }
}
fn build(board: Board, light: RwSignal<bool>) -> Result<AnyView, ChartError> {
    let scenes = board.model.with_untracked(|model| {
        model.gallery(Rect {
            x: 23.,
            y: 17.,
            w: 320.,
            h: 195.,
        })
    })?;
    #[cfg(feature = "widgets")]
    let linked = linked(board);
    #[cfg(not(feature = "widgets"))]
    let linked = ();
    let plots = scenes
        .into_iter()
        .enumerate()
        .map(move |(i, s)| {
            let scene = Arc::new(s);
            let svg = board.plot(i, Surface::Svg, Arc::clone(&scene));
            let canvas = board.plot(i, Surface::Canvas, scene);
            view! {{svg}{canvas}}
        })
        .collect_view();
    Effect::new(move |_| {
        let theme = light.get();
        board.model.update(|m| m.light = theme)
    });
    let append = move |_| {
        if let Some(result) = board.model.try_update(Dashboard::append) {
            board.record(result)
        }
    };
    let stream = stream::stream(light, board.error)?;
    Ok(view! {<h2>"Telemetry · SVG and Canvas"</h2>
    <div class="actions">
    <button id="append" on:click=append>"Append sample"</button>
    <button id="correct" disabled=move||!matches!(board.inspect.get(),Some((_,Item::Sample(1,_)))) on:click=move|_|board.correct()>"Correct North sample"</button>
    <button id="latest" on:click=move|_|board.navigate(Command::Latest)>"Live"</button>
    <button on:click=move|_|board.navigate(Command::Preset(5.))>"Last 5 s"</button>
    <button on:click=move|_|board.navigate(Command::Reset)>"Reset"</button>
    <output id="range">{move||board.range()}</output>
    <output id="inspect">{move||board.readout()}</output>
    </div>{linked}<section id="plots" class="samples plots">{plots}</section>{stream}}
    .into_any())
}

#[cfg(feature = "widgets")]
fn linked(board: Board) -> AnyView {
    use panes_leptos::{Control, ControlEvent, CssPanels};
    use panes_widgets::{Checkbox, Intent, Widget};
    let layout = match panes::Layout::row(["filter", "metric"]) {
        Ok(layout) => layout,
        Err(e) => {
            board.error.set(e.to_string());
            return ().into_any();
        }
    };
    let filter = layout.tree().panels_by_kind("filter").first().copied();
    let only_north = Signal::derive(move || {
        let checked = match board.model.with(|m| m.filtered) {
            true => Checkbox::Checked,
            false => Checkbox::Unchecked,
        };
        Arc::new(Widget::checkbox(106, "North only", checked))
    });
    let metric = Signal::derive(move || {
        Arc::new(Widget::formatted_metric(107, "Inspection", board.readout()))
    });
    let action = Callback::new(move |event: ControlEvent| {
        if event.intent == Intent::Toggle {
            board.model.update(|model| model.filtered = !model.filtered);
            board.ticks.update(|n| *n += 1);
        }
    });
    let panel = move |id| {
        let snapshot = match filter == Some(id) {
            true => only_north,
            false => metric,
        };
        view! {<Control view=snapshot on_action=action/>}
    };
    view!{<div id="linked" style="height:5em"><CssPanels layout=layout scope=23 panel=panel/></div>}.into_any()
}
