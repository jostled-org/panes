use std::fmt::Write;

pub struct Metric<'a> {
    pub value: Option<f64>,
    pub unit: &'a str,
    pub change: Option<f64>,
    pub age_seconds: Option<u64>,
}
impl Metric<'_> {
    pub fn format(&self, precision: u8) -> Box<str> {
        let digits = usize::from(precision);
        let mut text = match self.value.filter(|v| v.is_finite()) {
            Some(value) => format!("{value:.digits$}"),
            None => return "Unavailable".into(),
        };
        if !self.unit.is_empty() {
            write!(text, " {}", self.unit).ok();
        }
        if let Some(delta) = self.change.filter(|v| v.is_finite()) {
            write!(text, " ({delta:+.digits$})").ok();
        }
        if let Some(age) = self.age_seconds {
            write!(text, " · {age}s ago").ok();
        }
        text.into_boxed_str()
    }
}
