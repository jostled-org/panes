use crate::{ControlError, Field, FilterBuilder, Intent, Key, Mark, Operator, Part, Widget};

/// A draft remains editable on validation failure. Only commit changes the predicate list.
pub struct FilterEditor<'a> {
    fields: &'a [(&'a str, Field)],
    index: usize,
    op: Operator,
    draft: String,
    open: bool,
}
impl<'a> FilterEditor<'a> {
    pub fn new(fields: &'a [(&'a str, Field)]) -> Result<Self, ControlError> {
        if fields.is_empty() {
            return Err(ControlError::InvalidColumn);
        }
        Ok(Self {
            fields,
            index: 0,
            op: Operator::Equal,
            draft: String::new(),
            open: false,
        })
    }
    pub fn apply(
        &mut self,
        intent: Intent,
        text: &str,
        filters: &mut FilterBuilder,
    ) -> Result<(), ControlError> {
        match intent {
            Intent::Add => self.open = true,
            Intent::Remove(key) => filters.remove(key),
            _ if !self.open => return Err(ControlError::InvalidPredicate),
            Intent::NextField => {
                self.index = (self.index + 1) % self.fields.len();
                self.op = Operator::Equal;
            }
            Intent::NextOperator => self.op = self.next_operator(),
            Intent::Edit => {
                self.draft.clear();
                self.draft.push_str(text);
            }
            Intent::Commit => self.commit(filters)?,
            Intent::Dismiss => self.cancel(),
            _ => return Err(ControlError::InvalidPredicate),
        }
        Ok(())
    }
    fn cancel(&mut self) {
        self.open = false;
        self.draft.clear();
    }
    fn commit(&mut self, filters: &mut FilterBuilder) -> Result<(), ControlError> {
        let key = match filters.clauses().iter().map(|p| p.key).max() {
            Some(last) => last.checked_add(1).ok_or(ControlError::OutOfBounds)?,
            None => 1,
        };
        filters.add(key, self.fields[self.index].1, self.op, &self.draft)?;
        self.cancel();
        Ok(())
    }
    fn next_operator(&self) -> Operator {
        match (self.fields[self.index].1, self.op) {
            (Field::Text(_), Operator::Equal) => Operator::Contains,
            (Field::Number(_), Operator::Equal) => Operator::Less,
            (Field::Number(_), Operator::Less) => Operator::Greater,
            _ => Operator::Equal,
        }
    }
    pub fn view(&self, key: Key, name: &str, filters: &FilterBuilder) -> Widget {
        let mut view = Widget::filter_rows(key, name, filters, |clause| {
            let label = match self.fields.iter().find(|(_, f)| *f == clause.field) {
                Some((name, _)) => *name,
                None => "Field",
            };
            crate::collections::predicate_label(label, clause)
        });
        if !self.open {
            return view.line(Part::button("+ Add filter", Intent::Add));
        }
        let (label, field) = self.fields[self.index];
        view.push([
            Part::button(label, Intent::NextField),
            Part::button(format!("{:?}", self.op), Intent::NextOperator)
                .disabled(matches!(field, Field::Boolean(_))),
        ]);
        view.push([Part::new(self.draft.as_str(), Mark::Field).action(Intent::Edit)]);
        view.push([
            Part::button("Apply", Intent::Commit),
            Part::button("Cancel", Intent::Dismiss),
        ]);
        view
    }
}
