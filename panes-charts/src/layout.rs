use crate::{data::Data, scene::valid, *};
use panes::Rect;
use std::fmt::Write;

impl Chart<'_> {
    pub fn resolve(&self, bounds: Rect, labels: &impl Labels) -> Result<Scene, ChartError> {
        if !valid(bounds) || !self.font_size.is_finite() || self.font_size <= 0. {
            return Err(ChartError::Geometry);
        }
        if self.cursor.is_some_and(|x| !x.is_finite()) {
            return Err(ChartError::Coordinate);
        }
        let data = Data::prepare(self)?;
        let mut scene = self.frame(bounds, &data, labels)?;
        if bounds.area() == 0. {
            return Ok(scene);
        }
        scene.backdrop(self, labels)?;
        scene.axes(self, &data, labels)?;
        let populated = match self.kind {
            Kind::Gauge { value, .. } => {
                scene.gauge(self, value.clean(), labels);
                true
            }
            Kind::Donut => scene.donut(self, &data, labels)?,
            Kind::Heatmap => {
                scene.heatmap(self, &data, labels);
                data.rows
                    .iter()
                    .flat_map(|r| &r.entries)
                    .any(|p| scene.x.contains(p.x) && p.value.number().is_some())
            }
            Kind::Topology { nodes, links } => {
                scene.topology(nodes, links)?;
                !nodes.is_empty()
            }
            Kind::Selector(view) => {
                scene.selector(view, labels);
                true
            }
            _ => scene.cartesian(self, &data, labels),
        };
        if !populated {
            scene.summary.push_str(" · No data");
            scene.label(
                Point::new(scene.plot.x, scene.plot.center().1),
                "No data",
                scene.theme.text,
            );
        }
        scene.foreground(self, labels)?;
        scene.finish(self, labels)?;
        Ok(scene)
    }
    fn frame(
        &self,
        bounds: Rect,
        data: &Data<'_>,
        labels: &impl Labels,
    ) -> Result<Scene, ChartError> {
        let size = self.font_size;
        let horizontal = matches!(
            self.kind,
            Kind::Bar(Orientation::Horizontal) | Kind::Gauge { .. }
        );
        let left = match self.kind {
            Kind::Sparkline => 0.,
            Kind::Gauge { .. } | Kind::Selector(_) | Kind::Donut | Kind::Topology { .. } => size,
            Kind::Heatmap => {
                data.rows
                    .iter()
                    .map(|r| labels.measure(r.series.name, size))
                    .fold(0., f32::max)
                    + size
            }
            _ if horizontal => {
                data.xs
                    .iter()
                    .map(|x| labels.measure(&self.label(*x, labels), size))
                    .fold(0., f32::max)
                    + size
            }
            _ => {
                [data.y.min, data.y.max, data.y.at(0.5)]
                    .iter()
                    .map(|x| labels.measure(&self.y_label(*x, labels), size))
                    .fold(0., f32::max)
                    + size
            }
        };
        let (top, bottom, right) = match self.kind {
            Kind::Sparkline => (0., 0., 0.),
            _ => (size * 2., size * 2., size),
        };
        let (l, t, b, r) = (
            left.min(bounds.w * 0.34),
            top.min(bounds.h * 0.22),
            bottom.min(bounds.h * 0.22),
            right.min(bounds.w * 0.1),
        );
        let plot = Rect {
            x: bounds.x + l,
            y: bounds.y + t,
            w: (bounds.w - l - r).max(0.),
            h: (bounds.h - t - b).max(0.),
        };
        if !valid(plot) {
            return Err(ChartError::Geometry);
        }
        let mut summary = format!(
            "{} {} · {} to {} · {} to {}",
            self.title,
            self.unit,
            self.label(data.x.min, labels),
            self.label(data.x.max, labels),
            self.y_label(data.y.min, labels),
            self.y_label(data.y.max, labels)
        );
        let mut legend = Vec::new();
        for row in &data.rows {
            let s = row.series;
            write!(summary, " · {}", s.name).ok();
            legend.push(Legend {
                id: s.id,
                name: s.name.into(),
                color: self.theme.color(s.id),
                description: None,
            });
        }
        let background = Mark {
            clip: bounds,
            color: self.theme.background,
            shape: Shape::Box(bounds),
        };
        Ok(Scene {
            bounds,
            plot,
            theme: self.theme,
            font_size: size,
            x: data.x,
            y: data.y,
            horizontal,
            title: self.title.into(),
            summary,
            legend,
            ticks: Vec::new(),
            marks: vec![background],
            targets: Vec::new(),
            selection: self.selected,
        })
    }
    pub(crate) fn describe(&self, value: Value, labels: &impl Labels) -> String {
        let reading = match (self.coordinate(value), value) {
            (Some(n), _) => n,
            (_, Value::Unavailable) => return "Unavailable".to_owned(),
            _ => return "Missing".to_owned(),
        };
        let mut text = match value {
            Value::Bytes(bytes) => bytes.to_string(),
            _ => labels.number(reading),
        };
        if !self.unit.is_empty() {
            write!(text, " {}", self.unit).ok();
        }
        if matches!(value, Value::Stale(_)) {
            text.push_str(" · Stale")
        }
        for threshold in self.thresholds {
            let state = match threshold.active(reading) {
                true => "active",
                false => "clear",
            };
            write!(text, " · {} {state}", threshold.label).ok();
        }
        text
    }
}
impl Scene {
    fn axes(
        &mut self,
        c: &Chart<'_>,
        data: &Data<'_>,
        labels: &impl Labels,
    ) -> Result<(), ChartError> {
        if matches!(
            c.kind,
            Kind::Sparkline
                | Kind::Donut
                | Kind::Topology { .. }
                | Kind::Gauge { .. }
                | Kind::Selector(_)
        ) {
            return Ok(());
        }
        let r = self.plot;
        let size = self.font_size;
        let count = ((r.w / (size * 6.)).clamp(1., 12.)) as usize;
        let continuous;
        let xs = match c.axis {
            Axis::Categories(_) => &data.xs,
            _ if matches!(c.kind, Kind::Heatmap | Kind::Bar(_)) => &data.xs,
            _ => {
                continuous = (0..=count)
                    .map(|i| self.x.at(i as f64 / count as f64))
                    .collect();
                &continuous
            }
        };
        let mut last = f32::NEG_INFINITY;
        for x in xs.iter().copied().filter(|x| data.x.contains(*x)) {
            let label = c.label(x, labels);
            let p = self.project(x, self.y.min);
            self.tick(p, x, label, self.horizontal, &mut last, labels)?;
        }
        if matches!(c.kind, Kind::Heatmap) {
            return Ok(());
        }
        let n = (r.h / (size * 2.5)).clamp(1., 6.) as usize;
        last = f32::NEG_INFINITY;
        for i in 0..=n {
            let y = self.y.at(match self.horizontal {
                true => i as f64 / n as f64,
                false => 1. - i as f64 / n as f64,
            });
            let p = self.project(self.x.min, y);
            self.line(p, self.project(self.x.max, y), self.theme.grid);
            let text = match c.kind {
                Kind::Stacked { percent: true, .. } => format!("{}%", labels.number(y)),
                _ => c.y_label(y, labels),
            };
            self.tick(p, y, text, !self.horizontal, &mut last, labels)?;
        }
        Ok(())
    }
    fn tick(
        &mut self,
        p: Point,
        value: f64,
        text: String,
        side: bool,
        last: &mut f32,
        labels: &impl Labels,
    ) -> Result<(), ChartError> {
        let size = self.font_size;
        let w = width(labels, &text, size)?;
        let r = self.plot;
        let (anchor, start, end) = match side {
            true => (
                Point::new(r.x - w - 4., p.y),
                p.y - size * 0.5,
                p.y + size * 0.5,
            ),
            false => {
                let x = (p.x - w * 0.5)
                    .min(self.bounds.x + self.bounds.w - w)
                    .max(r.x);
                (Point::new(x, r.y + r.h + size), x, x + w)
            }
        };
        if start < *last + 4.
            || anchor.x < self.bounds.x
            || anchor.x + w > self.bounds.x + self.bounds.w
            || anchor.y + size * 0.5 > self.bounds.y + self.bounds.h
        {
            return Ok(());
        }
        *last = end;
        self.label(anchor, &text, self.theme.text);
        self.ticks.push(Tick {
            position: p,
            label: text.into(),
            value,
        });
        Ok(())
    }
    fn finish(&mut self, c: &Chart<'_>, labels: &impl Labels) -> Result<(), ChartError> {
        if let Some(target) = self.targets.iter().find(|t| Some(t.id) == self.selection) {
            let p = target.anchor;
            write!(self.summary, " · Selected {}", target.description).ok();
            self.mark(Shape::Dot(p, 5.), self.theme.text);
            self.mark(Shape::Dot(p, 2.), self.theme.background);
        }
        self.header(c, labels)?;
        if self.marks.iter().any(|m| !m.finite())
            || self
                .targets
                .iter()
                .any(|t| !t.anchor.finite() || !t.x.is_finite())
        {
            return Err(ChartError::Geometry);
        }
        Ok(())
    }
    fn header(&mut self, c: &Chart<'_>, labels: &impl Labels) -> Result<(), ChartError> {
        let r = self.bounds;
        let size = self.font_size;
        let mut pos = Point::new(r.x + 5., r.y + size);
        let show = !matches!(c.kind, Kind::Sparkline) && self.plot.y - r.y >= size * 1.5;
        let title = format!("{} {}", c.title, c.unit);
        let w = width(labels, &title, size)?;
        if show && w + 6. <= r.w {
            self.label(pos, &title, self.theme.text);
            pos.x += w + 12.;
        }
        for i in 0..self.legend.len() {
            let id = self.legend[i].id;
            let target = match c.cursor {
                Some(x) => self.nearest(id, x),
                None => self
                    .selected()
                    .filter(|t| matches!(t.id,Item::Sample(k,_) if k==id)),
            };
            let description = target.map(|t| Box::from(t.description.as_ref()));
            let entry = &mut self.legend[i];
            entry.description = description;
            let text = match &entry.description {
                Some(d) => d.as_ref(),
                None => &entry.name,
            };
            let w = width(labels, text, size)?;
            if show && c.legend && pos.x + w + 10. < r.x + r.w {
                self.marks.push(Mark {
                    clip: r,
                    shape: Shape::Text(pos, text.into()),
                    color: entry.color,
                });
                pos.x += w + 13.;
            }
        }
        Ok(())
    }
}
fn width(labels: &impl Labels, text: &str, size: f32) -> Result<f32, ChartError> {
    let w = labels.measure(text, size);
    if !w.is_finite() || w < 0. {
        return Err(ChartError::Geometry);
    }
    Ok(w)
}
