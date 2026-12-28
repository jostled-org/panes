use crate::{Input, Key, Kind, Mark, Node, Part, Slider, State};
use panes::Rect;

/// A request to the application. Collection operations use application keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Activate,
    Toggle,
    Edit,
    Open,
    Dismiss,
    Choose(Key),
    Expand(Key),
    Set(i64),
    Sort(usize),
    Page(usize),
    Remove(Key),
    Add,
    Commit,
    NextField,
    NextOperator,
    AdjustSeconds(i64),
    Navigate {
        from: Option<(Key, usize)>,
        motion: crate::Motion,
    },
    Scroll(isize),
    ResizeColumn(usize, i32),
    Follow(bool),
}

/// Collection semantics for accessibility bridges and reactive renderers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Structure {
    #[default]
    Plain,
    Table(Option<(usize, crate::Order)>),
    TreeGrid,
    Grid {
        first: usize,
        total: usize,
        focus: Option<(Key, usize)>,
    },
}

/// A renderer-independent snapshot. Rebuild it from the model when data changes.
pub struct Widget {
    pub key: Key,
    pub name: Box<str>,
    pub kind: Kind,
    pub state: State,
    pub focused: bool,
    pub structure: Structure,
    pub(crate) cursor: Option<usize>,
    pub(crate) composite: Option<crate::Composite>,
    pub(crate) lines: Vec<Box<[Part]>>,
    #[cfg(feature = "egui")]
    pub(crate) password: Option<Box<str>>,
}

impl Widget {
    pub(crate) fn new(key: Key, name: &str, kind: Kind) -> Self {
        Self {
            key,
            name: name.into(),
            kind,
            state: State::Ready,
            focused: false,
            structure: Structure::Plain,
            cursor: None,
            composite: None,
            lines: Vec::new(),
            #[cfg(feature = "egui")]
            password: None,
        }
    }
    pub(crate) fn push(&mut self, parts: impl IntoIterator<Item = Part>) {
        let line: Box<[_]> = parts.into_iter().collect();
        if !line.is_empty() {
            self.lines.push(line);
        }
    }
    pub(crate) fn line(mut self, part: Part) -> Self {
        self.push([part]);
        self
    }
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }
    pub fn focus_part(mut self, index: usize) -> Self {
        self.cursor = Some(index);
        self.focused = true;
        self
    }
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[Part]> + DoubleEndedIterator {
        self.lines.iter().map(AsRef::as_ref)
    }
    pub fn parts(&self) -> impl Iterator<Item = &Part> {
        self.rows().flatten()
    }
    pub fn enabled(&self) -> bool {
        matches!(self.state, State::Ready | State::Invalid)
    }
    pub fn node(&self, bounds: Rect) -> Node<'_> {
        let node = Node::new(self.key, bounds, &self.name, self.kind).state(self.state);
        if node.kind_is_passive()
            && self
                .parts()
                .any(|part| part.intent.is_some() && !part.disabled)
        {
            return node.composite();
        }
        let part = match self.parts().next() {
            Some(part) => part,
            None => return node,
        };
        match part.mark {
            Mark::Check(value) => node.with_value(value.value()),
            Mark::Switch(true) => node.with_value("true"),
            Mark::Switch(false) => node.with_value("false"),
            Mark::Disclosure(open) => node.expanded(open),
            Mark::Field
            | Mark::Multiline
            | Mark::Number
            | Mark::Date
            | Mark::Slider(..)
            | Mark::Progress(Some(_))
            | Mark::Metric => node.with_value(&part.text),
            _ => node,
        }
    }
    /// Native drawing and hit testing use the same geometry, including panel offsets.
    pub fn layout(&self, area: Rect) -> impl Iterator<Item = (Rect, &Part)> {
        let height = area.h / self.lines.len().max(1) as f32;
        self.rows().enumerate().flat_map(move |(index, line)| {
            let row = Rect {
                y: area.y + height * index as f32,
                h: height,
                ..area
            };
            cells(row, line)
        })
    }
    pub fn action(&self, index: usize) -> Option<Intent> {
        let part = self.parts().nth(index)?;
        self.intent(part)
    }
    pub(crate) fn intent(&self, part: &Part) -> Option<Intent> {
        part.intent.filter(|_| self.enabled() && !part.disabled)
    }
    pub(crate) fn choose_cursor(&mut self, key: Option<Key>) {
        let index = self
            .parts()
            .position(|part| matches!(part.intent,Some(Intent::Choose(id)) if Some(id)==key));
        self.cursor = index;
    }
    pub fn cursor(&self) -> Option<usize> {
        if matches!(self.structure, Structure::Grid { focus: Some(_), .. }) {
            return self.cursor;
        }
        self.cursor
            .or_else(|| self.parts().position(|part| self.intent(part).is_some()))
    }
    /// Move within a composite control. A false return lets the host move to a different panel.
    pub fn navigate(&mut self, area: Rect, direction: crate::Direction) -> bool {
        let start = self.cursor().and_then(|id| self.layout(area).nth(id));
        let origin = match start {
            Some((rect, _)) if self.focused => rect.center(),
            _ => return false,
        };
        let next = self
            .layout(area)
            .enumerate()
            .filter(|(_, (_, part))| self.intent(part).is_some())
            .filter_map(|(index, (rect, _))| {
                crate::focus::distance(origin, rect.center(), direction)
                    .map(|distance| (distance, index))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match next {
            Some((_, index)) => {
                self.cursor = Some(index);
                true
            }
            None => false,
        }
    }
    pub fn input(&self, area: Rect, input: Input) -> Option<Intent> {
        match input {
            Input::Pointer(x, y) | Input::Touch(x, y) => self.hit(area, x, y),
            Input::Activate if self.focused => self.activate_cursor(),
            Input::Move(direction) if self.focused => {
                let mut slider = self.slider_model()?;
                slider.adjust(direction).map(Intent::Set)
            }
            Input::Escape if self.focused => self
                .parts()
                .filter_map(|p| self.intent(p))
                .find(|i| *i == Intent::Dismiss),
            _ => None,
        }
    }
    pub(crate) fn slider_model(&self) -> Option<Slider> {
        let part = self.parts().next()?;
        self.intent(part)?;
        match part.mark {
            Mark::Slider(scale, value) => Slider::new(scale, value).ok(),
            _ => None,
        }
    }
    fn hit(&self, area: Rect, pointer_x: f32, pointer_y: f32) -> Option<Intent> {
        let (bounds, part) = self
            .layout(area)
            .find(|(rect, _)| rect.w > 0. && rect.h > 0. && rect.contains(pointer_x, pointer_y))?;
        match self.intent(part)? {
            Intent::Set(_) => self
                .slider_model()?
                .drag(bounds, pointer_x)
                .map(Intent::Set),
            intent => Some(intent),
        }
    }
}

fn cells(area: Rect, line: &[Part]) -> impl Iterator<Item = (Rect, &Part)> {
    let total: f64 = line.iter().map(|part| f64::from(part.weight)).sum();
    let mut offset = 0.;
    line.iter().map(move |part| {
        let start = (offset / total) as f32;
        offset += f64::from(part.weight);
        let end = (offset / total) as f32;
        (
            Rect {
                x: area.x + area.w * start,
                w: area.w * (end - start),
                ..area
            },
            part,
        )
    })
}
