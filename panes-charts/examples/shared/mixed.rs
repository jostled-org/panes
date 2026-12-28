use super::gallery::Dashboard;
use panes::{Layout, PanelId};
use panes_charts::{ChartError, Scene};
use panes_widgets::{Checkbox, Widget};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Failure {
    #[error(transparent)]
    Chart(#[from] ChartError),
    #[error(transparent)]
    Layout(#[from] panes::PaneError),
    #[error("dashboard panel is unavailable")]
    Panel,
}
pub struct Mixed {
    pub layout: Layout,
    pub filter: Widget,
    pub metric: Widget,
    pub scene: Scene,
    pub chart_id: PanelId,
    pub filter_id: PanelId,
    pub metric_id: PanelId,
}
impl Mixed {
    pub fn new(app: &Dashboard, width: f32, height: f32, index: usize) -> Result<Self, Failure> {
        let layout = Layout::row(["filter", "plot", "metric"])?;
        let frame = layout.resolve(width, height)?;
        let panel = |name: &str| {
            frame
                .panels()
                .find(|p| p.kind == name)
                .map(|p| (p.id, *p.rect))
                .ok_or(Failure::Panel)
        };
        let (filter_id, _) = panel("filter")?;
        let (chart_id, bounds) = panel("plot")?;
        let (metric_id, _) = panel("metric")?;
        let scene = app
            .gallery(bounds)?
            .into_iter()
            .nth(index)
            .ok_or(Failure::Panel)?;
        let checked = match app.filtered {
            true => Checkbox::Checked,
            false => Checkbox::Unchecked,
        };
        let filter = Widget::checkbox(11, "North only", checked);
        let metric = match scene.selected() {
            Some(t) => t.metric(13, "Inspection"),
            None => Widget::formatted_metric(13, "Inspection", "Inspect a value"),
        };
        Ok(Self {
            layout,
            scene,
            filter,
            metric,
            chart_id,
            filter_id,
            metric_id,
        })
    }
    pub fn widget(&self, id: PanelId) -> Option<&Widget> {
        match id {
            key if key == self.filter_id => Some(&self.filter),
            key if key == self.metric_id => Some(&self.metric),
            _ => None,
        }
    }
    #[cfg(all(feature = "css", feature = "wasm"))]
    pub fn web(&self, width: f32, height: f32, wasm: bool) -> Result<String, Failure> {
        let lookup = |id| match id == self.chart_id {
            true => Some(self.scene.svg()),
            false => self.widget(id).map(Widget::html),
        };
        match wasm {
            true => Ok(panes_charts::render_wasm(
                &self.layout.resolve(width, height)?,
                lookup,
            )),
            false => Ok(panes_charts::render_css(&self.layout, lookup)),
        }
    }
}
