use crate::{ControlError, State};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Progress {
    Indeterminate,
    Fraction(f32),
}
impl Progress {
    pub fn determinate(done: u64, total: u64) -> Result<Self, ControlError> {
        if total == 0 || done > total {
            return Err(ControlError::InvalidRange);
        }
        Ok(Self::Fraction(done as f32 / total as f32))
    }
    pub fn value(self) -> Option<Box<str>> {
        match self {
            Self::Indeterminate => None,
            Self::Fraction(value) => Some(format!("{:.0}%", value * 100.).into_boxed_str()),
        }
    }
}

pub struct Loading {
    reduced_motion: bool,
}
impl Loading {
    pub fn new(reduced_motion: bool) -> Self {
        Self { reduced_motion }
    }
    pub fn progress(&self) -> Progress {
        Progress::Indeterminate
    }
    pub fn state(&self) -> State {
        State::Busy
    }
    pub fn phase(&self, millis: u64) -> f32 {
        match self.reduced_motion {
            true => 0.,
            false => (millis % 1000) as f32 / 1000.,
        }
    }
}
