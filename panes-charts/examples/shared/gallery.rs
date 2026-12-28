use panes::Rect;
use panes_charts::*;

#[derive(Default)]
pub struct Dashboard {
    pub light: bool,
    pub filtered: bool,
    pub selected: Option<Item>,
    pub correction: Option<Sample>,
    pub appended: u32,
    pub window: Option<Window>,
}
impl Dashboard {
    pub fn view(&self) -> Result<Window, ChartError> {
        match self.window {
            Some(view) => Ok(view),
            None => Ok(Window::new(Domain::new(
                0.,
                11. + f64::from(self.appended),
            )?)),
        }
    }
    pub fn append(&mut self) -> Result<(), ChartError> {
        let mut view = self.view()?;
        self.appended += 1;
        let latest = 11. + f64::from(self.appended);
        view.update(Domain::new((latest - 63.).max(0.), latest)?);
        self.window = Some(view);
        Ok(())
    }
    pub fn gallery(&self, r: Rect) -> Result<Vec<Scene>, ChartError> {
        self.with_charts(|charts| {
            charts
                .iter()
                .map(|chart| chart.resolve(r, &DefaultLabels))
                .collect()
        })
    }
    pub fn with_charts<T>(
        &self,
        render: impl FnOnce(&[Chart<'_>]) -> Result<T, ChartError>,
    ) -> Result<T, ChartError> {
        let window = self.view()?;
        let first = self.appended.saturating_sub(52);
        let mut points: Vec<_> = (first..=11 + self.appended).map(sample).collect();
        points.extend(
            self.correction
                .filter(|sample| sample.x >= f64::from(first)),
        );
        let other: Vec<_> = (first..=11 + self.appended)
            .step_by(2)
            .map(|i| Sample::new(i.into(), 18. + f64::from(i * 7 % 28)))
            .collect();
        let mut lines = [
            Series::new(1, "North", &points),
            Series::new(2, "West", &other),
        ];
        lines[1].hidden = self.filtered;
        let a = [
            Sample::new(0., 18.),
            Sample::new(1., 31.),
            Sample::new(2., 9.),
        ];
        let b = [Sample::new(0., -9.), Sample::new(1., 21.), Sample::gap(2.)];
        let groups = [Series::new(1, "Today", &a), Series::new(2, "Change", &b)];
        let nodes = [
            Node {
                id: 1,
                x: 1.,
                y: 0.,
                label: "Edge",
                status: "OK",
            },
            Node {
                id: 2,
                x: 0.,
                y: 1.,
                label: "Relay",
                status: "Busy",
            },
            Node {
                id: 3,
                x: 2.,
                y: 1.,
                label: "Backup",
                status: "Idle",
            },
        ];
        let capacity = Domain::new(0., 100.)?;
        let bands = [Annotation::Band {
            range: Domain::new(75., 100.)?,
            label: "Reserve",
        }];
        let mut charts = [
            Chart::new("Latency", Kind::Line, &lines),
            Chart::new("Trend", Kind::Sparkline, &lines[..1]),
            Chart::new("Volume", Kind::Bar(Orientation::Vertical), &groups),
            Chart::new(
                "Capacity",
                Kind::Gauge {
                    range: capacity,
                    value: Value::Known(64.),
                },
                &[],
            ),
            Chart::new("Traffic", Kind::Area { baseline: 0. }, &lines),
            Chart::new(
                "Stack",
                Kind::Stacked {
                    style: Stack::Bars,
                    percent: false,
                },
                &groups,
            ),
            Chart::new("Share", Kind::Donut, &groups[..1]),
            Chart::new("Activity", Kind::Heatmap, &groups),
            Chart::new(
                "Network",
                Kind::Topology {
                    nodes: &nodes,
                    links: &[Link { from: 1, to: 2 }],
                },
                &[],
            ),
            Chart::new("Range", Kind::Selector(window), &[]),
        ];
        for i in [0, 1, 4] {
            charts[i].axis = Axis::Time;
            charts[i].x_range = Some(window.range());
            charts[i].cursor = window.cursor();
            charts[i].unit = "ms";
        }
        for i in [0, 4] {
            charts[i].thresholds = &[Threshold {
                value: 40.,
                side: Limit::Above,
                inclusive: true,
                label: "High",
            }];
            charts[i].events = &[Event {
                id: 42,
                time: 6.,
                category: "Probe",
                severity: "Warning",
                details: "Retry",
            }];
        }
        charts[3].unit = "%";
        charts[3].annotations = &bands;
        for i in [2, 5, 6, 7] {
            charts[i].axis = Axis::Categories(&["East", "North", "West"]);
        }
        charts[7].legend = false;
        for c in &mut charts {
            c.theme = match self.light {
                true => Theme::light(),
                false => Theme::dark(),
            };
            c.selected = self.selected;
        }
        render(&charts)
    }
}
fn sample(i: u32) -> Sample {
    match i {
        5 => Sample::gap(i.into()),
        7 => Sample {
            x: i.into(),
            value: Value::Stale(47.),
        },
        _ => Sample::new(i.into(), 12. + f64::from(i * 13 % 43)),
    }
}
