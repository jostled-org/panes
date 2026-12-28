use crate::{
    Badge, EmptyState, Intent, Key, Kind, Loading, Mark, Metric, Part, Progress, State, Toasts,
    Tone, Widget,
};

impl Widget {
    pub fn tooltip(key: Key, text: &str) -> Self {
        Self::new(key, text, Kind::Tooltip).line(Part::new(text, Mark::Badge))
    }
    pub fn badge(key: Key, badge: &Badge<'_>) -> Self {
        Self::new(key, badge.text, Kind::Status)
            .line(Part::new(badge.text, Mark::Badge).tone(badge.tone))
    }
    pub fn toast(queue: &Toasts) -> Option<Self> {
        let (key, text) = queue.current()?;
        let mut view = Self::new(key, text, Kind::Status);
        view.push([
            Part::text(text).weight(1.75),
            Part::button("Dismiss", Intent::Dismiss),
        ]);
        Some(view)
    }
    pub fn dialog(key: Key, title: &str, message: &str) -> Self {
        Self::new(key, title, Kind::Dialog)
            .line(Part::new(title, Mark::Heading))
            .line(Part::text(message))
            .line(Part::button("Close", Intent::Dismiss))
    }
    pub fn drawer(key: Key, title: &str, items: &[crate::Item<'_>]) -> Self {
        let mut view = Self::new(key, title, Kind::Group);
        view.push([
            Part::new(title, Mark::Heading).weight(2.),
            Part::button("Close", Intent::Dismiss),
        ]);
        for item in items {
            view.push([Part::new(item.name, Mark::Link)
                .action(Intent::Choose(item.key))
                .disabled(!item.enabled)]);
        }
        view
    }
    pub fn loading(key: Key, name: &str, loading: &Loading, millis: u64) -> Self {
        Self::new(key, name, Kind::Progress)
            .state(loading.state())
            .line(Part::new(name, Mark::Loading(loading.phase(millis))))
    }
    pub fn progress(key: Key, name: &str, value: Progress) -> Self {
        let fraction = match value {
            Progress::Fraction(f) => Some(f.clamp(0., 1.)),
            Progress::Indeterminate => None,
        };
        let text = match value.value() {
            Some(text) => text,
            None => name.into(),
        };
        Self::new(key, name, Kind::Progress).line(Part::new(text, Mark::Progress(fraction)))
    }
    pub fn metric(key: Key, name: &str, metric: &Metric<'_>, precision: u8) -> Self {
        Self::formatted_metric(key, name, metric.format(precision))
    }
    pub fn formatted_metric(key: Key, name: &str, text: impl Into<Box<str>>) -> Self {
        Self::new(key, name, Kind::Metric).line(Part::new(text, Mark::Metric).tone(Tone::Accent))
    }
    pub fn empty(key: Key, empty: &EmptyState, recovery: &str) -> Self {
        let view = Self::new(key, empty.message, Kind::Group).line(Part::text(empty.message));
        match empty.recover() {
            Some(action) => view.line(Part::button(recovery, Intent::Choose(action))),
            None => view.state(State::Empty),
        }
    }
}
