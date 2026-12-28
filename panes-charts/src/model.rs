use crate::{Domain, Item, Labels, Window};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    Bytes(u64),
    Known(f64),
    Stale(f64),
    Missing,
    Unavailable,
}
impl Value {
    pub fn relative(self, origin: u64) -> Option<f64> {
        match self {
            Self::Bytes(bytes) => Some((i128::from(bytes) - i128::from(origin)) as f64),
            _ => self.number(),
        }
    }
    pub fn number(self) -> Option<f64> {
        match self {
            Self::Bytes(n) => Some(n as f64),
            Self::Known(v) | Self::Stale(v) if v.is_finite() => Some(v),
            _ => None,
        }
    }
    pub(crate) fn clean(self) -> Self {
        match self {
            Self::Known(v) | Self::Stale(v) if !v.is_finite() => Self::Missing,
            _ => self,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub x: f64,
    pub value: Value,
}
impl Sample {
    pub fn bytes(x: f64, bytes: u64) -> Self {
        Self {
            x,
            value: Value::Bytes(bytes),
        }
    }
    pub fn new(position: f64, value: f64) -> Self {
        Self {
            x: position,
            value: Value::Known(value).clean(),
        }
    }
    pub fn gap(x: f64) -> Self {
        Self {
            x,
            value: Value::Missing,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Series<'a> {
    pub id: u64,
    pub name: &'a str,
    pub samples: &'a [Sample],
    pub hidden: bool,
}
impl<'a> Series<'a> {
    pub fn new(id: u64, name: &'a str, samples: &'a [Sample]) -> Self {
        Self {
            id,
            name,
            samples,
            hidden: false,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Axis<'a> {
    Numeric,
    Time,
    Categories(&'a [&'a str]),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Orientation {
    Vertical,
    Horizontal,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stack {
    Bars,
    Areas,
}
#[derive(Clone, Copy, Debug)]
pub struct Node<'a> {
    pub id: u64,
    pub label: &'a str,
    pub status: &'a str,
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub from: u64,
    pub to: u64,
}
#[derive(Clone, Copy, Debug)]
pub enum Kind<'a> {
    Line,
    Sparkline,
    Bar(Orientation),
    Gauge {
        range: Domain,
        value: Value,
    },
    Area {
        baseline: f64,
    },
    Stacked {
        style: Stack,
        percent: bool,
    },
    Donut,
    Heatmap,
    Topology {
        nodes: &'a [Node<'a>],
        links: &'a [Link],
    },
    Selector(Window),
}

#[derive(Clone, Copy, Debug)]
pub enum Limit {
    Above,
    Below,
}
#[derive(Clone, Copy, Debug)]
pub struct Threshold<'a> {
    pub label: &'a str,
    pub value: f64,
    pub side: Limit,
    pub inclusive: bool,
}
impl Threshold<'_> {
    pub fn active(self, value: f64) -> bool {
        (match self.side {
            Limit::Above => value > self.value,
            Limit::Below => value < self.value,
        }) || (self.inclusive && value == self.value)
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Annotation<'a> {
    Text { x: f64, y: f64, text: &'a str },
    Reference { y: f64, label: &'a str },
    Interval { range: Domain, label: &'a str },
    Band { range: Domain, label: &'a str },
}
#[derive(Clone, Copy, Debug)]
pub struct Event<'a> {
    pub id: u64,
    pub time: f64,
    pub category: &'a str,
    pub severity: &'a str,
    pub details: &'a str,
}

pub type Color = [u8; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub background: Color,
    pub text: Color,
    pub grid: Color,
    pub emphasis: Color,
    pub alert: Color,
    pub series: [Color; 8],
}
impl Theme {
    pub const fn dark() -> Self {
        Self {
            background: [9, 19, 30],
            text: [239, 244, 250],
            grid: [54, 74, 94],
            emphasis: [159, 246, 206],
            alert: [255, 171, 130],
            series: [
                [159, 246, 206],
                [109, 188, 255],
                [255, 192, 110],
                [210, 165, 255],
                [250, 140, 160],
                [85, 222, 235],
                [241, 224, 94],
                [189, 215, 144],
            ],
        }
    }
    pub const fn light() -> Self {
        Self {
            background: [247, 250, 249],
            text: [24, 39, 55],
            grid: [198, 214, 222],
            emphasis: [10, 78, 65],
            alert: [151, 51, 23],
            series: [
                [15, 120, 97],
                [31, 96, 188],
                [168, 82, 15],
                [125, 60, 180],
                [184, 42, 78],
                [0, 118, 147],
                [130, 100, 0],
                [71, 109, 29],
            ],
        }
    }
    pub fn color(self, id: u64) -> Color {
        self.series[id as usize % self.series.len()]
    }
}
pub(crate) fn blend(a: Color, b: Color, f: f32) -> Color {
    std::array::from_fn(|i| (a[i] as f32 * (1. - f) + b[i] as f32 * f) as u8)
}

pub struct Chart<'a> {
    pub title: &'a str,
    pub kind: Kind<'a>,
    pub series: &'a [Series<'a>],
    pub unit: &'a str,
    pub byte_origin: u64,
    pub axis: Axis<'a>,
    pub x_range: Option<Domain>,
    pub y_range: Option<Domain>,
    pub theme: Theme,
    pub font_size: f32,
    pub legend: bool,
    pub selected: Option<Item>,
    pub cursor: Option<f64>,
    pub thresholds: &'a [Threshold<'a>],
    pub annotations: &'a [Annotation<'a>],
    pub events: &'a [Event<'a>],
}
impl<'a> Chart<'a> {
    pub fn new(title: &'a str, kind: Kind<'a>, series: &'a [Series<'a>]) -> Self {
        Self {
            title,
            kind,
            series,
            unit: "",
            byte_origin: 0,
            axis: Axis::Numeric,
            x_range: None,
            y_range: None,
            theme: Theme::dark(),
            font_size: 12.,
            legend: true,
            selected: None,
            cursor: None,
            thresholds: &[],
            annotations: &[],
            events: &[],
        }
    }
    pub(crate) fn label(&self, x: f64, labels: &impl Labels) -> String {
        match self.axis {
            Axis::Numeric => labels.number(x),
            Axis::Time => labels.time(x),
            Axis::Categories(names) => names.get(x as usize).copied().into_iter().collect(),
        }
    }
}

impl Chart<'_> {
    /// Convert to a relative coordinate only after subtracting the byte origin exactly.
    pub fn coordinate(&self, value: Value) -> Option<f64> {
        value.relative(self.byte_origin)
    }
    pub(crate) fn y_label(&self, y: f64, labels: &impl Labels) -> String {
        match self.byte_origin {
            0 => labels.number(y),
            origin => i128::from(origin)
                .saturating_add(y.round() as i128)
                .to_string(),
        }
    }
}
