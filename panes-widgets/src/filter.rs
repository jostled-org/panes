use crate::decimal::Decimal;
use crate::{ControlError, Key, Row};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Number(usize),
    Boolean(usize),
    Text(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Equal,
    Contains,
    Greater,
    Less,
}
#[derive(Debug, PartialEq)]
pub enum Value {
    Number(f64),
    /// Base-ten input whose digits would be lost by conversion to binary64.
    Decimal(Box<str>),
    Boolean(bool),
    Text(Box<str>),
}
#[derive(Debug, PartialEq)]
pub struct Predicate {
    pub key: Key,
    pub field: Field,
    pub operator: Operator,
    pub value: Value,
}

impl Predicate {
    fn parse(field: Field, operator: Operator, raw: &str) -> Result<Value, ControlError> {
        match (field, operator) {
            (Field::Number(_), Operator::Contains) => Err(ControlError::InvalidPredicate),
            (Field::Number(_), _) => numeric_value(raw),
            (Field::Boolean(_), Operator::Equal) => raw
                .parse()
                .map(Value::Boolean)
                .map_err(|_| ControlError::InvalidValue),
            (Field::Text(_), Operator::Equal | Operator::Contains) => Ok(Value::Text(raw.into())),
            _ => Err(ControlError::InvalidPredicate),
        }
    }
    pub fn matches(&self, row: Row<'_>) -> bool {
        let column = match self.field {
            Field::Text(i) | Field::Boolean(i) | Field::Number(i) => i,
        };
        let cell = match row.cells.get(column) {
            Some(&text) => text,
            None => return false,
        };
        match (&self.value, self.operator) {
            (Value::Text(text), Operator::Contains) => cell.contains(text.as_ref()),
            (Value::Text(text), Operator::Equal) => cell == text.as_ref(),
            (Value::Boolean(value), Operator::Equal) => cell.parse() == Ok(*value),
            (Value::Number(value), operator) => number_matches(cell, operator, &value.to_string()),
            (Value::Decimal(value), operator) => number_matches(cell, operator, value),
            _ => false,
        }
    }
}
fn numeric_value(raw: &str) -> Result<Value, ControlError> {
    let decimal = Decimal::parse(raw).ok_or(ControlError::InvalidValue)?;
    let value = raw.parse::<f64>().map_err(|_| ControlError::InvalidValue)?;
    if !value.is_finite() {
        return Err(ControlError::InvalidValue);
    }
    if value.abs() >= 9_007_199_254_740_992. {
        return Ok(Value::Decimal(raw.into()));
    }
    match Decimal::parse(&value.to_string()) {
        Some(n) if decimal.compare(&n).is_eq() => Ok(Value::Number(value)),
        _ => Ok(Value::Decimal(raw.into())),
    }
}
fn number_matches(text: &str, operator: Operator, expected: &str) -> bool {
    let order = match (Decimal::parse(text), Decimal::parse(expected)) {
        (Some(a), Some(b)) => a.compare(&b),
        _ => return false,
    };
    match operator {
        Operator::Less => order.is_lt(),
        Operator::Greater => order.is_gt(),
        Operator::Equal => order.is_eq(),
        Operator::Contains => false,
    }
}

#[derive(Default)]
pub struct FilterBuilder(Vec<Predicate>);
impl FilterBuilder {
    pub fn add(
        &mut self,
        key: Key,
        field: Field,
        operator: Operator,
        raw: &str,
    ) -> Result<(), ControlError> {
        if self.0.iter().any(|p| p.key == key) {
            return Err(ControlError::DuplicateKey);
        }
        let value = Predicate::parse(field, operator, raw)?;
        self.0.push(Predicate {
            key,
            field,
            operator,
            value,
        });
        Ok(())
    }
    pub fn remove(&mut self, key: Key) {
        self.0.retain(|p| p.key != key);
    }
    pub fn clauses(&self) -> &[Predicate] {
        &self.0
    }
    pub fn matches(&self, row: Row<'_>) -> bool {
        self.0.iter().all(|p| p.matches(row))
    }
    pub fn into_filter(self) -> Box<[Predicate]> {
        self.0.into_boxed_slice()
    }
}
