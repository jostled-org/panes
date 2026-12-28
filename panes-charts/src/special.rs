use crate::{
    data::{Data, Row},
    model::blend,
    *,
};
use panes::Rect;
use std::{collections::BTreeMap, f32::consts::TAU, fmt::Write};

impl Scene {
    pub(crate) fn gauge(&mut self, c: &Chart<'_>, value: Value, labels: &impl Labels) {
        let r = self.plot;
        let mut description = c.describe(value, labels);
        let (x, y) = r.center();
        let track = Rect {
            y: y - r.h * 0.12,
            h: r.h * 0.24,
            ..r
        };
        self.mark(Shape::Box(track), self.theme.grid);
        let mut anchor = Point::new(x, y);
        let outside = c.coordinate(value).is_some_and(|v| !self.y.contains(v));
        let color = match outside {
            true => {
                description.push_str(" · Out of range");
                self.theme.alert
            }
            false => self.theme.emphasis,
        };
        if let Some(n) = c.coordinate(value) {
            let fraction = self.y.fraction(n).clamp(0., 1.) as f32;
            self.mark(
                Shape::Box(Rect {
                    w: track.w * fraction,
                    ..track
                }),
                color,
            );
            anchor.x = r.x + track.w * fraction;
        }
        write!(self.summary, " · {description}").ok();
        self.mark(
            Shape::Text(Point::new(r.x, y + r.h * 0.3), description.as_str().into()),
            self.theme.text,
        );
        self.add(Target {
            id: Item::Gauge,
            value,
            x: 0.,
            anchor,
            zone: Zone::Box(r),
            description: description.into_boxed_str(),
        });
    }
    pub(crate) fn selector(&mut self, window: Window, labels: &impl Labels) {
        let r = self.plot;
        let range = window.range();
        let a = self.project(range.min, self.y.min).x;
        let b = self.project(range.max, self.y.min).x;
        self.mark(
            Shape::Box(Rect {
                x: a,
                w: b - a,
                ..r
            }),
            self.theme.grid,
        );
        for (handle, time, x) in [(Handle::Start, range.min, a), (Handle::End, range.max, b)] {
            let anchor = Point::new(x, r.center().1);
            let zone = Rect {
                x: x - 4.,
                w: 8.,
                ..r
            };
            self.mark(Shape::Box(zone), self.theme.emphasis);
            let description = format!("{handle:?} {}", labels.time(time));
            self.add(Target {
                id: Item::Handle(handle),
                x: time,
                value: Value::Known(time),
                description: description.into_boxed_str(),
                anchor,
                zone: Zone::Box(zone),
            });
        }
        let mut text = format!(
            "{} – {} · {:?}",
            labels.time(range.min),
            labels.time(range.max),
            window.mode()
        );
        if !window.covered() {
            text.push_str(" · Outside history")
        }
        write!(self.summary, " · {text}").ok();
        self.mark(
            Shape::Text(Point::new(r.x + 6., r.center().1), text.into_boxed_str()),
            self.theme.text,
        );
    }
    pub(crate) fn donut(
        &mut self,
        c: &Chart<'_>,
        data: &Data<'_>,
        labels: &impl Labels,
    ) -> Result<bool, ChartError> {
        let (total, measured) = data
            .rows
            .iter()
            .flat_map(|r| &r.entries)
            .filter(|p| p.value.number().is_some())
            .try_fold((0., false), |(sum, _), p| match p.end {
                v if v < 0. => Err(ChartError::NegativeWeight(v)),
                v => Ok((sum + v, true)),
            })?;
        if !total.is_finite() {
            return Err(ChartError::Domain(0., total));
        }
        if total == 0. && measured {
            self.summary.push_str(" · Zero total");
            self.label(
                Point::new(self.plot.x, self.plot.center().1),
                "Zero total",
                self.theme.text,
            );
        }
        let mut start = 0.;
        for (s, p) in data
            .rows
            .iter()
            .flat_map(|r| r.entries.iter().map(move |p| (r.series, p)))
        {
            let fraction = match total > 0. {
                true => p.end / total,
                false => 0.,
            };
            let end = start + TAU * fraction as f32;
            let color = self.theme.color(s.id.wrapping_add(p.x as u64));
            let (anchor, zone) = self.slice(start, end, color);
            let mut description = format!(
                "{} · {} · {}",
                s.name,
                c.label(p.x, labels),
                c.describe(p.value, labels)
            );
            if p.value.number().is_some() && total > 0. {
                write!(description, " ({:.2}%)", fraction * 100.).ok();
            }
            self.add(Target {
                id: Item::Sample(s.id, p.x),
                anchor,
                x: p.x,
                value: p.value,
                zone,
                description: description.into_boxed_str(),
            });
            start = end;
        }
        Ok(measured)
    }
    fn slice(&mut self, start: f32, end: f32, color: Color) -> (Point, Zone) {
        let r = self.plot;
        let center = Point::new(r.center().0, r.center().1);
        let outer = r.w.min(r.h) * 0.49;
        let inner = outer * 0.54;
        let point = |angle: f32, radius: f32| {
            Point::new(
                center.x + angle.cos() * radius,
                center.y + angle.sin() * radius,
            )
        };
        let n = ((end - start) * 18.).ceil() as usize;
        for i in 0..n {
            let angle = |j| start + (end - start) * j as f32 / n as f32;
            let (a, b) = (angle(i), angle(i + 1));
            let points = [
                point(a, inner),
                point(a, outer),
                point(b, outer),
                point(b, inner),
            ];
            self.mark(Shape::Polygon(Box::new(points)), color);
        }
        (
            point((start + end) * 0.5, (inner + outer) * 0.5),
            Zone::Ring {
                center,
                inner,
                outer,
                start,
                end,
            },
        )
    }
    pub(crate) fn heatmap(&mut self, c: &Chart<'_>, data: &Data<'_>, labels: &impl Labels) {
        let r = self.plot;
        let height = r.h / data.rows.len().max(1) as f32;
        for (i, row) in data.rows.iter().enumerate() {
            let band = Rect {
                y: r.y + i as f32 * height,
                h: height,
                ..r
            };
            self.heat_row(row, band, c, &data.xs, labels);
        }
        let scale = format!(
            "{} – {} · × missing",
            c.y_label(self.y.min, labels),
            c.y_label(self.y.max, labels)
        );
        write!(self.summary, " · {scale}").ok();
        let width = labels.measure(&scale, self.font_size);
        if width < r.w * 0.6 {
            self.label(
                Point::new(r.x + r.w - width, self.bounds.y + self.font_size),
                &scale,
                self.theme.text,
            )
        }
    }
    fn heat_row(
        &mut self,
        row: &Row<'_>,
        band: Rect,
        c: &Chart<'_>,
        xs: &[f64],
        labels: &impl Labels,
    ) {
        let s = row.series;
        let width = band.w * (data::spacing(xs) / self.x.span()).min(1.) as f32;
        let name_width = labels.measure(s.name, self.font_size);
        if name_width < band.x - self.bounds.x && band.h >= self.font_size {
            self.label(
                Point::new(self.bounds.x, band.center().1),
                s.name,
                self.theme.text,
            )
        }
        for &x in xs {
            if !self.x.contains(x) {
                continue;
            }
            let value = match row.at(x) {
                Some(p) => p.value,
                None => Value::Missing,
            };
            let anchor = Point::new(self.project(x, self.y.min).x, band.center().1);
            let rect = Rect {
                x: anchor.x - width * 0.5,
                w: width,
                ..band
            };
            match c.coordinate(value) {
                Some(y) => self.mark(
                    Shape::Box(rect),
                    blend(
                        self.theme.grid,
                        self.theme.emphasis,
                        self.y.fraction(y).clamp(0., 1.) as f32,
                    ),
                ),
                None => (),
            }
            self.quality(anchor, value);
            let description = format!(
                "{} · {} · {}",
                s.name,
                c.label(x, labels),
                c.describe(value, labels)
            );
            self.add(Target {
                id: Item::Sample(s.id, x),
                anchor,
                x,
                value,
                zone: Zone::Box(rect),
                description: description.into_boxed_str(),
            });
        }
    }
    pub(crate) fn topology(
        &mut self,
        nodes: &[Node<'_>],
        links: &[Link],
    ) -> Result<(), ChartError> {
        let mut positions = BTreeMap::new();
        for node in nodes {
            if !node.x.is_finite() || !node.y.is_finite() {
                return Err(ChartError::Coordinate);
            }
            let mut p = self.project(node.x, node.y);
            let r = self.plot;
            p.x = padding(p.x, r.x, r.w);
            p.y = padding(p.y, r.y, r.h);
            if positions.insert(node.id, p).is_some() {
                return Err(ChartError::Duplicate(node.id));
            }
        }
        let get = |id| {
            positions
                .get(&id)
                .copied()
                .ok_or(ChartError::UnknownNode(id))
        };
        for link in links {
            self.line(get(link.from)?, get(link.to)?, self.theme.grid);
        }
        for node in nodes {
            let p = get(node.id)?;
            self.mark(Shape::Dot(p, 5.), self.theme.color(node.id));
            let text = format!("{} · {}", node.label, node.status);
            let w = text.chars().count() as f32 * self.font_size * 0.61;
            let x = (p.x + 8.)
                .min(self.plot.x + self.plot.w - w)
                .max(self.plot.x);
            self.mark(
                Shape::Text(Point::new(x, p.y), text.as_str().into()),
                self.theme.text,
            );
            self.add(Target {
                id: Item::Node(node.id),
                x: node.x,
                anchor: p,
                value: Value::Known(node.y),
                description: text.into_boxed_str(),
                zone: Zone::Near(9.),
            });
        }
        Ok(())
    }
}
fn padding(x: f32, start: f32, width: f32) -> f32 {
    let m = (width * 0.5).min(8.);
    x.max(start + m).min(start + width - m)
}
