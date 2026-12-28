/// Override time to choose time units and zone. Measure in the same units as the panel.
pub trait Labels {
    fn number(&self, n: f64) -> String {
        match n.abs() {
            v if v >= 1e6 || (v > 0. && v < 0.01) => format!("{n:.3e}"),
            _ => format!("{n:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned(),
        }
    }
    fn time(&self, n: f64) -> String {
        self.number(n)
    }
    fn measure(&self, text: &str, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.61
    }
}
pub struct DefaultLabels;
impl Labels for DefaultLabels {}
