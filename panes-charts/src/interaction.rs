use crate::{ChartError, Point, Scene, Target};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Domain {
    pub(crate) min: f64,
    pub(crate) max: f64,
}
impl Domain {
    pub fn new(min: f64, max: f64) -> Result<Self, ChartError> {
        if min >= max || !(max - min).is_finite() {
            return Err(ChartError::Domain(min, max));
        }
        Ok(Self { min, max })
    }
    pub fn start(self) -> f64 {
        self.min
    }
    pub fn end(self) -> f64 {
        self.max
    }
    pub fn span(self) -> f64 {
        self.max - self.min
    }
    pub fn contains(self, x: f64) -> bool {
        (self.min..=self.max).contains(&x)
    }
    pub fn fraction(self, x: f64) -> f64 {
        (x - self.min) / self.span()
    }
    pub fn at(self, f: f64) -> f64 {
        self.min + self.span() * f
    }
    pub(crate) fn auto(values: impl Iterator<Item = f64>) -> Result<Self, ChartError> {
        let (lo, hi) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v), b.max(v))
        });
        match (lo, hi) {
            (f64::INFINITY, f64::NEG_INFINITY) => Self::new(0., 1.),
            _ if lo == hi => {
                let delta = (lo.abs() * 0.01).max(1.);
                Self::new((lo - delta).max(f64::MIN), (hi + delta).min(f64::MAX))
            }
            _ => Self::new(lo, hi),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Live,
    Fixed,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Handle {
    Start,
    End,
    Both,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Absolute(Domain),
    Preset(f64),
    Adjust(Handle, f64),
    Pan(f64),
    Zoom { center: f64, factor: f64 },
    Reset,
    Latest,
    Cursor(Option<f64>),
}
/// Share one instance between plots. A false return means no change to propagate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    history: Domain,
    range: Domain,
    mode: Mode,
    cursor: Option<f64>,
    duration: f64,
}
impl Window {
    pub fn new(history: Domain) -> Self {
        Self {
            history,
            range: history,
            mode: Mode::Live,
            cursor: None,
            duration: history.span(),
        }
    }
    pub fn range(self) -> Domain {
        self.range
    }
    pub fn history(self) -> Domain {
        self.history
    }
    pub fn mode(self) -> Mode {
        self.mode
    }
    pub fn cursor(self) -> Option<f64> {
        self.cursor
    }
    pub fn covered(self) -> bool {
        self.history.contains(self.range.min) && self.history.contains(self.range.max)
    }
    pub fn update(&mut self, history: Domain) -> bool {
        self.history = history;
        if self.mode == Mode::Live {
            self.follow(self.duration)
        }
        self.covered()
    }
    fn follow(&mut self, duration: f64) {
        self.duration = duration;
        self.range = Domain {
            min: (self.history.max - duration)
                .min(self.history.max.next_down())
                .max(self.history.min),
            max: self.history.max,
        };
        self.mode = Mode::Live;
    }
    pub fn apply(&mut self, command: Command) -> Result<bool, ChartError> {
        let mut next = *self;
        next.change(command)?;
        let changed = *self != next;
        *self = next;
        Ok(changed)
    }
    fn change(&mut self, command: Command) -> Result<(), ChartError> {
        match command {
            Command::Cursor(Some(x)) if !x.is_finite() => return Err(ChartError::Coordinate),
            Command::Cursor(x) => self.cursor = x,
            Command::Preset(d)
                if !d.is_finite() || d <= 0. || self.history.max - d >= self.history.max =>
            {
                return Err(ChartError::Domain(0., d));
            }
            Command::Preset(d) => self.follow(d),
            Command::Latest => self.follow(self.range.span()),
            Command::Reset => *self = Self::new(self.history),
            Command::Absolute(d) => return self.select(d),
            Command::Pan(d) => return self.adjust(Handle::Both, d),
            Command::Adjust(handle, d) => return self.adjust(handle, d),
            Command::Zoom { center, factor } => return self.zoom(center, factor),
        }
        Ok(())
    }
    fn select(&mut self, d: Domain) -> Result<(), ChartError> {
        if !self.history.contains(d.min) || !self.history.contains(d.max) {
            return Err(ChartError::Outside);
        }
        self.range = d;
        self.mode = Mode::Fixed;
        Ok(())
    }
    fn adjust(&mut self, handle: Handle, d: f64) -> Result<(), ChartError> {
        let (a, b) = match handle {
            Handle::Start => (d, 0.),
            Handle::End => (0., d),
            Handle::Both => (d, d),
        };
        self.select(Domain::new(self.range.min + a, self.range.max + b)?)
    }
    fn zoom(&mut self, center: f64, factor: f64) -> Result<(), ChartError> {
        if !self.range.contains(center) || factor <= 0. || !factor.is_finite() {
            return Err(ChartError::Outside);
        }
        let scale = |x: f64| center + (x - center) / factor;
        self.select(Domain::new(
            scale(self.range.min).max(self.history.min),
            scale(self.range.max).min(self.history.max),
        )?)
    }
    pub fn drag(
        &mut self,
        selector: &Scene,
        handle: Handle,
        from: f32,
        to: f32,
    ) -> Result<bool, ChartError> {
        self.apply(Command::Adjust(
            handle,
            selector.x_value(to) - selector.x_value(from),
        ))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    Hover(Point),
    Pointer(Point),
    Touch(Point),
    Next,
    Previous,
    Activate,
    Blur,
    Escape,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Inspection {
    pub focused: Option<Item>,
    pub hovered: Option<Item>,
    pub selected: Option<Item>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Item {
    Sample(u64, f64),
    Node(u64),
    Event(u64),
    Annotation(usize),
    Threshold(usize),
    Handle(Handle),
    Gauge,
}
impl Inspection {
    /// Resolve each input against the current frame. A stable identity may
    /// have a corrected value, label or position since the previous frame.
    pub fn route<'a>(&mut self, scene: &'a Scene, input: Input) -> Option<&'a Target> {
        let id = match input {
            Input::Hover(p) => {
                self.hovered = scene.hit(p).map(|t| t.id);
                self.hovered
            }
            Input::Pointer(p) | Input::Touch(p) => {
                let target = scene.hit(p)?;
                self.focused = Some(target.id);
                self.selected = self.focused;
                self.selected
            }
            Input::Next | Input::Previous => {
                self.focused = scene.step(self.focused, input == Input::Next);
                self.focused
            }
            Input::Activate => {
                self.selected = self.focused;
                self.selected
            }
            Input::Blur => {
                self.focused = None;
                self.hovered = None;
                None
            }
            Input::Escape => {
                *self = Self::default();
                None
            }
        };
        scene.find(id?)
    }
}

impl Scene {
    /// Resolve a drag against the rendered handles. Keep the resulting command in data units.
    pub fn range_drag(&self, from: Point, to: Point) -> Option<Command> {
        if !self.bounds.contains(from.x, from.y) || !to.finite() || self.plot.w <= 0. {
            return None;
        }
        let left = self.find(Item::Handle(Handle::Start))?;
        let right = self.find(Item::Handle(Handle::End))?;
        let handle = match self.hit(from).map(|hit| hit.id) {
            Some(Item::Handle(handle)) => handle,
            _ if (left.anchor.x..=right.anchor.x).contains(&from.x) => Handle::Both,
            _ => return None,
        };
        let delta = self.x_value(to.x) - self.x_value(from.x);
        (delta.is_finite() && delta != 0.).then_some(Command::Adjust(handle, delta))
    }
}
