#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Checkbox {
    Checked,
    #[default]
    Unchecked,
    Mixed,
}
impl Checkbox {
    pub fn value(self) -> &'static str {
        match self {
            Self::Checked => "true",
            Self::Unchecked => "false",
            Self::Mixed => "mixed",
        }
    }
    pub fn toggle(&mut self) -> Self {
        *self = match self {
            Self::Checked => Self::Unchecked,
            _ => Self::Checked,
        };
        *self
    }
}
