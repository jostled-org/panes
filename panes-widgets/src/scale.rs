use crate::{ControlError, Direction};
use panes::Rect;

/// Exact integral ticks. The end points must both lie on the step lattice.
#[derive(Clone, Copy, Debug)]
pub struct Scale {
    min: i64,
    max: i64,
    step: i64,
}
impl Scale {
    pub fn new(min: i64, max: i64, step: i64) -> Result<Self, ControlError> {
        let span = max.checked_sub(min).ok_or(ControlError::InvalidRange)?;
        if step <= 0 || span <= 0 || span % step != 0 {
            return Err(ControlError::InvalidRange);
        }
        Ok(Self { min, max, step })
    }
    pub fn bounds(self) -> (i64, i64, i64) {
        (self.min, self.max, self.step)
    }
    fn validate(self, value: i64) -> Result<i64, ControlError> {
        if !(self.min..=self.max).contains(&value) {
            return Err(ControlError::OutOfBounds);
        }
        if (value - self.min) % self.step != 0 {
            return Err(ControlError::OffStep);
        }
        Ok(value)
    }
}

pub struct Slider {
    scale: Scale,
    value: i64,
}
impl Slider {
    pub fn scale(&self) -> Scale {
        self.scale
    }
    pub fn set(&mut self, value: i64) -> Result<Option<i64>, ControlError> {
        self.scale.validate(value)?;
        Ok(self.update(value))
    }
    pub fn new(scale: Scale, value: i64) -> Result<Self, ControlError> {
        Ok(Self {
            scale,
            value: scale.validate(value)?,
        })
    }
    pub fn value(&self) -> i64 {
        self.value
    }
    fn update(&mut self, next: i64) -> Option<i64> {
        let next = next.clamp(self.scale.min, self.scale.max);
        if self.value == next {
            return None;
        }
        self.value = next;
        Some(next)
    }
    pub fn adjust(&mut self, direction: Direction) -> Option<i64> {
        let step = match direction {
            Direction::Right | Direction::Up => self.scale.step,
            _ => -self.scale.step,
        };
        self.update(self.value.saturating_add(step))
    }
    pub fn drag(&mut self, track: Rect, pointer: f32) -> Option<i64> {
        if track.w <= 0. || !pointer.is_finite() {
            return None;
        }
        let position = ((pointer - track.x) / track.w).clamp(0., 1.) as f64;
        let (min, max, step) = self.scale.bounds();
        let count = (max - min) / step;
        let ticks = ((position * count as f64).round() as i64).min(count);
        self.update(min + ticks * step)
    }
}

/// Values use the smallest decimal unit. For example 125 at precision 2 means 1.25.
pub struct NumericInput {
    scale: Scale,
    precision: u8,
    value: i64,
    draft: String,
}
impl NumericInput {
    pub fn new(scale: Scale, precision: u8, value: i64) -> Result<Self, ControlError> {
        if precision > 18 {
            return Err(ControlError::Precision);
        }
        let mut field = Self {
            scale,
            precision,
            value: scale.validate(value)?,
            draft: String::new(),
        };
        field.cancel();
        Ok(field)
    }
    pub fn value(&self) -> i64 {
        self.value
    }
    pub fn edit(&mut self, draft: &str) {
        self.draft.clear();
        self.draft.push_str(draft);
    }
    pub fn draft(&self) -> &str {
        &self.draft
    }
    pub fn commit(&mut self) -> Result<i64, ControlError> {
        self.value = self
            .scale
            .validate(parse_decimal(&self.draft, self.precision)?)?;
        self.cancel();
        Ok(self.value)
    }
    pub fn cancel(&mut self) {
        let digits = self.precision as usize;
        let factor = 10_u64.pow(self.precision.into());
        let value = self.value.unsigned_abs();
        let sign = match self.value < 0 {
            true => "-",
            false => "",
        };
        self.draft = match digits {
            0 => self.value.to_string(),
            _ => format!("{sign}{}.{:0digits$}", value / factor, value % factor),
        };
    }
}

fn parse_decimal(draft: &str, precision: u8) -> Result<i64, ControlError> {
    let (whole, fraction) = match draft.split_once('.') {
        Some(parts) => parts,
        None => (draft, ""),
    };
    if fraction.len() > precision as usize {
        return Err(ControlError::Precision);
    }
    if !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ControlError::InvalidValue);
    }
    let integral = whole
        .parse::<i128>()
        .map_err(|_| ControlError::InvalidValue)?;
    let digits = fraction
        .bytes()
        .fold(0_i128, |sum, d| sum * 10 + i128::from(d - b'0'));
    let sign = match draft.starts_with('-') {
        true => -1,
        false => 1,
    };
    let base = integral
        .checked_mul(10_i128.pow(precision.into()))
        .ok_or(ControlError::OutOfBounds)?;
    let delta = digits * 10_i128.pow(u32::from(precision) - fraction.len() as u32);
    let value = base
        .checked_add(sign * delta)
        .ok_or(ControlError::OutOfBounds)?;
    i64::try_from(value).map_err(|_| ControlError::OutOfBounds)
}
