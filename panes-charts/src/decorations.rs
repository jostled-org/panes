use crate::{model::blend, *};
use panes::Rect;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

impl Scene {
    pub(crate) fn backdrop(
        &mut self,
        c: &Chart<'_>,
        labels: &impl Labels,
    ) -> Result<(), ChartError> {
        for (i, &annotation) in c.annotations.iter().enumerate() {
            if !self.visible_annotation(annotation)? {
                continue;
            }
            let (p, label) = match annotation {
                Annotation::Text { x, y, text } => (self.project(x, y), text),
                Annotation::Reference { y, label } => {
                    let a = self.project(self.x.min, y);
                    self.line(a, self.project(self.x.max, y), self.theme.emphasis);
                    (a, label)
                }
                Annotation::Band { range, label } => (self.shade(range, false), label),
                Annotation::Interval { range, label } => (self.shade(range, true), label),
            };
            self.note(Item::Annotation(i), p, label, labels);
        }
        Ok(())
    }
    fn visible_annotation(&self, a: Annotation<'_>) -> Result<bool, ChartError> {
        match a {
            Annotation::Text { x, y, .. } => {
                check(x)?;
                check(y)?;
                Ok(self.x.contains(x) && self.y.contains(y))
            }
            Annotation::Reference { y, .. } => {
                check(y)?;
                Ok(self.y.contains(y))
            }
            Annotation::Interval { range, .. } => {
                Ok(range.min <= self.x.max && range.max >= self.x.min)
            }
            Annotation::Band { range, .. } => {
                Ok(range.min <= self.y.max && range.max >= self.y.min)
            }
        }
    }
    fn shade(&mut self, d: Domain, interval: bool) -> Point {
        let axis = match interval {
            true => self.x,
            false => self.y,
        };
        let d = Domain {
            min: d.min.max(axis.min),
            max: d.max.min(axis.max),
        };
        let (a, b) = match interval {
            true => (
                self.project(d.min, self.y.min),
                self.project(d.max, self.y.max),
            ),
            false => (
                self.project(self.x.min, d.min),
                self.project(self.x.max, d.max),
            ),
        };
        let r = Rect {
            x: a.x.min(b.x),
            y: a.y.min(b.y),
            w: (b.x - a.x).abs(),
            h: (b.y - a.y).abs(),
        };
        self.mark(
            Shape::Box(r),
            blend(self.theme.background, self.theme.alert, 0.23),
        );
        Point::new(r.x + r.w * 0.5, r.y + r.h * 0.5)
    }
    fn note(&mut self, id: Item, p: Point, label: &str, labels: &impl Labels) {
        write!(self.summary, " · {label}").ok();
        let size = self.font_size;
        let width = labels.measure(label, size);
        let pos = Point::new(p.x.max(self.plot.x), p.y.max(self.plot.y + size * 0.5));
        let occupied = self.targets.iter().any(|t| {
            matches!(t.id, Item::Threshold(_) | Item::Annotation(_))
                && (t.anchor.y - pos.y).abs() < size
        });
        if !occupied && pos.x + width <= self.plot.x + self.plot.w {
            self.mark(Shape::Text(pos, label.into()), self.theme.text);
        }
        let (x, y) = self.unproject(p);
        self.add(Target {
            id,
            x,
            anchor: p,
            value: Value::Known(y),
            description: label.into(),
            zone: Zone::Near(5.),
        })
    }
    pub(crate) fn foreground(
        &mut self,
        c: &Chart<'_>,
        labels: &impl Labels,
    ) -> Result<(), ChartError> {
        for (i, t) in c.thresholds.iter().enumerate() {
            check(t.value)?;
            if !self.y.contains(t.value) {
                continue;
            }
            let a = self.project(self.x.min, t.value);
            self.line(a, self.project(self.x.max, t.value), self.theme.alert);
            let op = match (t.side, t.inclusive) {
                (Limit::Above, true) => "≥",
                (Limit::Above, false) => ">",
                (Limit::Below, true) => "≤",
                (Limit::Below, false) => "<",
            };
            let text = format!("{} {op} {}", t.label, c.y_label(t.value, labels));
            self.note(Item::Threshold(i), a, &text, labels)
        }
        if let Some(x) = c.cursor.filter(|x| self.x.contains(*x)) {
            self.line(
                self.project(x, self.y.min),
                self.project(x, self.y.max),
                self.theme.emphasis,
            )
        }
        self.events(c.events, labels)
    }
    fn events(&mut self, events: &[Event<'_>], labels: &impl Labels) -> Result<(), ChartError> {
        let mut groups = BTreeMap::<i32, Vec<_>>::new();
        let mut ids = BTreeSet::new();
        for event in events {
            check(event.time)?;
            if !ids.insert(event.id) {
                return Err(ChartError::Duplicate(event.id));
            }
            if !self.x.contains(event.time) {
                continue;
            }
            let p = self.project(event.time, self.y.max);
            groups
                .entry(((p.x - self.plot.x) / 12.) as i32)
                .or_default()
                .push(event);
        }
        for group in groups.values() {
            let p = Point::new(self.project(group[0].time, self.y.max).x, self.plot.y + 6.);
            self.mark(Shape::Dot(p, 5.), self.theme.alert);
            if group.len() > 1 {
                self.mark(
                    Shape::Text(p, group.len().to_string().into_boxed_str()),
                    self.theme.text,
                );
            }
            for e in group {
                let text = format!(
                    "{} · {} · {} · {}",
                    labels.time(e.time),
                    e.category,
                    e.severity,
                    e.details
                );
                write!(self.summary, " · {text}").ok();
                self.add(Target {
                    id: Item::Event(e.id),
                    anchor: p,
                    x: e.time,
                    value: Value::Unavailable,
                    description: text.into_boxed_str(),
                    zone: Zone::Near(6.),
                })
            }
        }
        Ok(())
    }
}
fn check(v: f64) -> Result<(), ChartError> {
    match v.is_finite() {
        true => Ok(()),
        false => Err(ChartError::Coordinate),
    }
}
