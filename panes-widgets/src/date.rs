use crate::ControlError;
use time::{Duration, OffsetDateTime, format_description::well_known::Rfc3339};

/// A fixed UTC offset is retained for display. Bounds compare instants.
pub struct DateTimePicker {
    start: OffsetDateTime,
    end: OffsetDateTime,
    value: OffsetDateTime,
}
impl DateTimePicker {
    pub fn new(
        start: OffsetDateTime,
        end: OffsetDateTime,
        value: OffsetDateTime,
    ) -> Result<Self, ControlError> {
        if start > end {
            return Err(ControlError::InvalidRange);
        }
        let mut picker = Self { start, end, value };
        picker.choose(value)?;
        Ok(picker)
    }
    pub fn value(&self) -> OffsetDateTime {
        self.value
    }
    pub fn choose(&mut self, value: OffsetDateTime) -> Result<(), ControlError> {
        if !(self.start..=self.end).contains(&value) {
            return Err(ControlError::OutOfBounds);
        }
        self.value = value;
        Ok(())
    }
    pub fn type_value(&mut self, text: &str) -> Result<(), ControlError> {
        self.choose(OffsetDateTime::parse(text, &Rfc3339).map_err(|_| ControlError::InvalidDate)?)
    }
    pub fn advance(&mut self, amount: Duration) -> Result<(), ControlError> {
        self.choose(
            self.value
                .checked_add(amount)
                .ok_or(ControlError::OutOfBounds)?,
        )
    }
}

impl DateTimePicker {
    pub fn can_adjust(&self, seconds: i64) -> bool {
        self.value
            .checked_add(Duration::seconds(seconds))
            .is_some_and(|t| (self.start..=self.end).contains(&t))
    }
    pub fn apply(&mut self, intent: crate::Intent, text: &str) -> Result<(), ControlError> {
        match intent {
            crate::Intent::Edit => self.type_value(text),
            crate::Intent::AdjustSeconds(seconds) => self.advance(Duration::seconds(seconds)),
            _ => Err(ControlError::InvalidValue),
        }
    }
}
