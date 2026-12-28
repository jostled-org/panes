use crate::{ControlError, Key, Kind, Node, State, label::editor_lines, window};
use panes::Rect;
use std::{borrow::Cow, fmt, ops::Range};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Single,
    Multiline,
    Password,
}

/// Draft editing in UTF-8 byte offsets. A host translates native selection indices.
pub struct TextInput {
    mode: Mode,
    committed: String,
    draft: String,
    selection: Range<usize>,
    composition: Option<Range<usize>>,
    state: State,
}
impl fmt::Debug for TextInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextInput")
            .field("mode", &self.mode)
            .field("state", &self.state)
            .finish()
    }
}
impl TextInput {
    fn new(text: &str, mode: Mode) -> Self {
        Self {
            mode,
            committed: text.into(),
            draft: text.into(),
            selection: text.len()..text.len(),
            composition: None,
            state: State::Ready,
        }
    }
    pub fn single(text: &str) -> Self {
        Self::new(text, Mode::Single)
    }
    pub fn password(text: &str) -> Self {
        Self::new(text, Mode::Password)
    }
    pub fn multiline(text: &str) -> Self {
        Self::new(text, Mode::Multiline)
    }
    pub fn is_multiline(&self) -> bool {
        self.mode == Mode::Multiline
    }
    pub fn state(&self) -> State {
        self.state
    }
    pub fn set_read_only(&mut self, read_only: bool) {
        if self.composition.is_some() {
            self.cancel();
        }
        self.state = match read_only {
            true => State::ReadOnly,
            false => State::Ready,
        };
    }
    /// Raw value for the application. Use display() for presentation.
    pub fn text(&self) -> &str {
        &self.draft
    }
    pub fn display(&self) -> Cow<'_, str> {
        match self.mode {
            Mode::Password => Cow::Owned("•".repeat(self.draft.chars().count())),
            _ => Cow::Borrowed(&self.draft),
        }
    }
    pub fn node<'a>(&'a self, key: Key, bounds: Rect, name: &'a str) -> Node<'a> {
        let kind = match self.mode {
            Mode::Password => Kind::Password,
            _ => Kind::TextBox,
        };
        Node::new(key, bounds, name, kind)
            .state(self.state)
            .with_value(&self.draft)
    }
    pub fn selection(&self) -> Range<usize> {
        self.selection.clone()
    }
    pub fn select(&mut self, selection: Range<usize>) -> Result<(), ControlError> {
        if self.draft.get(selection.clone()).is_none() {
            return Err(ControlError::InvalidSelection);
        }
        self.selection = selection;
        Ok(())
    }
    fn replace(&mut self, value: &str, composing: bool) -> Result<(), ControlError> {
        if self.state == State::ReadOnly {
            return Err(ControlError::ReadOnly);
        }
        if self.mode != Mode::Multiline && value.contains(['\r', '\n']) {
            return Err(ControlError::InvalidValue);
        }
        let target = match self.composition.take() {
            Some(range) => range,
            None => self.selection.clone(),
        };
        let end = target.start + value.len();
        self.composition = composing.then_some(target.start..end);
        self.draft.replace_range(target, value);
        self.selection = end..end;
        self.state = State::Ready;
        Ok(())
    }
    pub fn replace_selection(&mut self, value: &str) -> Result<(), ControlError> {
        self.replace(value, false)
    }
    pub fn compose(&mut self, preedit: &str) -> Result<(), ControlError> {
        self.replace(preedit, true)
    }
    pub fn finish_composition(&mut self, value: &str) -> Result<(), ControlError> {
        self.replace(value, false)
    }
    pub fn commit(&mut self, valid: impl FnOnce(&str) -> bool) -> Result<&str, ControlError> {
        if self.state == State::ReadOnly {
            return Err(ControlError::ReadOnly);
        }
        if self.composition.is_some() {
            return Err(ControlError::Composing);
        }
        if !valid(&self.draft) {
            self.state = State::Invalid;
            return Err(ControlError::InvalidValue);
        }
        self.committed.clone_from(&self.draft);
        self.state = State::Ready;
        Ok(&self.committed)
    }
    pub fn cancel(&mut self) {
        self.draft.clone_from(&self.committed);
        self.selection = self.draft.len()..self.draft.len();
        self.composition = None;
        if self.state != State::ReadOnly {
            self.state = State::Ready;
        }
    }
    pub fn visible_lines<E>(
        &self,
        width: f32,
        rows: usize,
        scroll: usize,
        measure: impl Fn(&str) -> Result<f32, E>,
    ) -> Result<Vec<Cow<'_, str>>, E> {
        if rows == 0 {
            return Ok(Vec::new());
        }
        if self.mode == Mode::Password {
            return Ok(vec![self.display()]);
        }
        let mut lines = editor_lines(&self.draft, width, measure)?;
        let visible = window(lines.len(), scroll, rows);
        Ok(lines.drain(visible).collect())
    }
}
