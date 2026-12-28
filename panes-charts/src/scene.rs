use crate::{Color, Domain, Item, Theme, Value};
use panes::Rect;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
impl Point {
    pub fn new(left: f32, top: f32) -> Self {
        Self { x: left, y: top }
    }
    pub(crate) fn finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
    pub(crate) fn distance(self, b: Self) -> f32 {
        (self.x - b.x).hypot(self.y - b.y)
    }
}
#[derive(Debug, PartialEq)]
pub enum Shape {
    Line(Point, Point),
    Box(Rect),
    Polygon(Box<[Point]>),
    Dot(Point, f32),
    Text(Point, Box<str>),
}
#[derive(Debug, PartialEq)]
pub struct Mark {
    pub clip: Rect,
    pub shape: Shape,
    pub color: Color,
}
pub(crate) fn valid(r: Rect) -> bool {
    r.w >= 0.
        && r.h >= 0.
        && [r.x, r.y, r.w, r.h, r.x + r.w, r.y + r.h]
            .iter()
            .all(|n| n.is_finite())
}
impl Mark {
    pub fn finite(&self) -> bool {
        valid(self.clip)
            && match &self.shape {
                Shape::Line(a, b) => a.finite() && b.finite(),
                Shape::Polygon(points) => points.iter().all(|p| p.finite()),
                Shape::Box(r) => valid(*r),
                Shape::Dot(p, r) => p.finite() && r.is_finite() && *r >= 0.,
                Shape::Text(p, _) => p.finite(),
            }
    }
}
#[derive(Debug, PartialEq)]
pub struct Tick {
    pub position: Point,
    pub label: Box<str>,
    pub value: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zone {
    Near(f32),
    Box(Rect),
    Ring {
        center: Point,
        inner: f32,
        outer: f32,
        start: f32,
        end: f32,
    },
}
#[derive(Debug, PartialEq)]
pub struct Target {
    pub id: Item,
    pub anchor: Point,
    pub x: f64,
    pub value: Value,
    pub zone: Zone,
    pub description: Box<str>,
}
impl Target {
    pub fn contains(&self, p: Point) -> bool {
        match self.zone {
            Zone::Near(r) => p.distance(self.anchor) <= r,
            Zone::Box(r) => r.contains(p.x, p.y),
            Zone::Ring {
                center,
                inner,
                outer,
                start,
                end,
            } => {
                let angle = (p.y - center.y)
                    .atan2(p.x - center.x)
                    .rem_euclid(std::f32::consts::TAU);
                (inner..=outer).contains(&p.distance(center)) && (start..end).contains(&angle)
            }
        }
    }
}
#[derive(Debug, PartialEq)]
pub struct Legend {
    pub id: u64,
    pub name: Box<str>,
    pub color: Color,
    pub description: Option<Box<str>>,
}
#[derive(Debug, PartialEq)]
pub struct Scene {
    pub bounds: Rect,
    pub plot: Rect,
    pub theme: Theme,
    pub font_size: f32,
    pub x: Domain,
    pub y: Domain,
    pub horizontal: bool,
    pub title: Box<str>,
    pub summary: String,
    pub legend: Vec<Legend>,
    pub ticks: Vec<Tick>,
    pub marks: Vec<Mark>,
    pub targets: Vec<Target>,
    pub selection: Option<Item>,
}
impl Scene {
    pub fn x_value(&self, screen: f32) -> f64 {
        let (origin, width) = match self.horizontal {
            true => (self.plot.y, self.plot.h),
            false => (self.plot.x, self.plot.w),
        };
        self.x
            .at(f64::from((screen - origin) / width.max(f32::MIN_POSITIVE)))
    }
    pub fn project(&self, x: f64, y: f64) -> Point {
        let a = self.x.fraction(x) as f32;
        let b = self.y.fraction(y) as f32;
        let (u, v) = match self.horizontal {
            true => (b, a),
            false => (a, 1. - b),
        };
        Point::new(self.plot.x + u * self.plot.w, self.plot.y + v * self.plot.h)
    }
    pub fn unproject(&self, p: Point) -> (f64, f64) {
        let u = f64::from((p.x - self.plot.x) / self.plot.w.max(f32::MIN_POSITIVE));
        let v = f64::from((p.y - self.plot.y) / self.plot.h.max(f32::MIN_POSITIVE));
        match self.horizontal {
            true => (self.x.at(v), self.y.at(u)),
            false => (self.x.at(u), self.y.at(1. - v)),
        }
    }
    pub fn hit(&self, p: Point) -> Option<&Target> {
        if !self.plot.contains(p.x, p.y) {
            return None;
        }
        self.targets
            .iter()
            .rev()
            .filter(|t| t.contains(p))
            .min_by(|a, b| a.anchor.distance(p).total_cmp(&b.anchor.distance(p)))
    }
    pub fn find(&self, id: Item) -> Option<&Target> {
        self.targets.iter().find(|t| t.id == id)
    }
    pub fn selected(&self) -> Option<&Target> {
        self.find(self.selection?)
    }
    pub fn nearest(&self, series: u64, x: f64) -> Option<&Target> {
        self.targets
            .iter()
            .filter(|t| matches!(t.id,Item::Sample(id,_) if id==series))
            .min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()))
    }
    pub(crate) fn step(&self, from: Option<Item>, next: bool) -> Option<Item> {
        let n = self.targets.len();
        if n == 0 {
            return None;
        }
        let index = match (self.targets.iter().position(|t| Some(t.id) == from), next) {
            (Some(i), true) => (i + 1) % n,
            (Some(i), false) => (i + n - 1) % n,
            (None, true) => 0,
            (None, false) => n - 1,
        };
        Some(self.targets[index].id)
    }
    pub(crate) fn mark(&mut self, shape: Shape, color: Color) {
        self.marks.push(Mark {
            clip: self.plot,
            shape,
            color,
        })
    }
    pub(crate) fn label(&mut self, p: Point, text: &str, color: Color) {
        self.marks.push(Mark {
            clip: self.bounds,
            shape: Shape::Text(p, text.into()),
            color,
        })
    }
    pub(crate) fn add(&mut self, mut t: Target) {
        let r = self.plot;
        t.anchor.x = t.anchor.x.clamp(r.x, (r.x + r.w).next_down().max(r.x));
        t.anchor.y = t.anchor.y.clamp(r.y, (r.y + r.h).next_down().max(r.y));
        self.targets.push(t);
    }
    pub(crate) fn line(&mut self, a: Point, b: Point, color: Color) {
        self.mark(Shape::Line(a, b), color)
    }
    pub(crate) fn quality(&mut self, p: Point, value: Value) {
        match value {
            Value::Missing => self.cross(p, self.theme.text),
            Value::Unavailable => self.line(
                Point::new(p.x - 4., p.y),
                Point::new(p.x + 4., p.y),
                self.theme.text,
            ),
            Value::Stale(_) => {
                self.mark(Shape::Dot(p, 4.), self.theme.alert);
                self.mark(Shape::Dot(p, 2.5), self.theme.background);
            }
            _ => {}
        }
    }
    fn cross(&mut self, p: Point, color: Color) {
        for delta in [-3., 3.] {
            self.line(
                Point::new(p.x - 3., p.y - delta),
                Point::new(p.x + 3., p.y + delta),
                color,
            )
        }
    }
}
