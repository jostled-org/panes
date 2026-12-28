use leptos::prelude::*;
use panes::Rect;
use panes_charts::{
    Chart, ChartError, DefaultLabels, Domain, History, Kind, Sample, Scene, Series, Theme,
};
use panes_leptos::{ChartEvent, ChartView, Surface, Viewport};
use std::sync::Arc;

const CAPACITY: u32 = 65_536;
struct Stream {
    history: History,
    next: u32,
}
impl Stream {
    fn append(&mut self) -> Result<(), ChartError> {
        let throughput = f64::from(self.next.wrapping_mul(37) % 97);
        self.history
            .push(Sample::new(self.next.into(), throughput))?;
        self.next += 1;
        Ok(())
    }
    fn scene(&self, width: f32, light: bool) -> Result<Arc<Scene>, ChartError> {
        let range = Domain::new((self.next - CAPACITY).into(), (self.next - 1).into())?;
        let samples = self.history.visible(range, width.ceil() as usize);
        let series = [Series::new(3, "Throughput", &samples)];
        let mut chart = Chart::new("Stream", Kind::Line, &series);
        chart.theme = match light {
            true => Theme::light(),
            false => Theme::dark(),
        };
        chart
            .resolve(
                Rect {
                    x: 0.,
                    y: 0.,
                    w: width,
                    h: 230.,
                },
                &DefaultLabels,
            )
            .map(Arc::new)
    }
}
pub fn stream(light: RwSignal<bool>, error: RwSignal<String>) -> Result<AnyView, ChartError> {
    let mut stream = Stream {
        history: History::new(CAPACITY as usize)?,
        next: 0,
    };
    (0..CAPACITY).try_for_each(|_| stream.append())?;
    let scene = RwSignal::new(stream.scene(640., light.get_untracked())?);
    let source = RwSignal::new(stream);
    let width = RwSignal::new(640.);
    let resize = Callback::new(move |v: Viewport| width.set(v.width.max(1.)));
    let action = Callback::new(move |event| {
        if let ChartEvent::Failure(e) = event {
            error.set(e)
        }
    });
    Effect::new(
        move |_| match source.with(|s| s.scene(width.get(), light.get())) {
            Ok(next) => scene.set(next),
            Err(e) => error.set(e.to_string()),
        },
    );
    let feed = move |_| {
        if let Some(Err(e)) = source.try_update(Stream::append) {
            error.set(e.to_string())
        }
    };
    Ok(view!{
 <div class="actions"><h2>"65,536 samples"</h2><button id="feed" on:click=feed>"Advance"</button>
 <output id="points">{move||scene.with(|s|s.targets.len())}</output></div>
 <section id="stream" style="max-width:640px"><ChartView scene=scene surface=Surface::Canvas on_resize=resize on_event=action/></section>}.into_any())
}
