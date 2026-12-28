use crate::fit_text_with;
use panes::Rect;
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    Start,
    Center,
    End,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFlow {
    Wrap,
    Truncate,
}
pub struct Label<'a> {
    pub text: &'a str,
    pub align: Alignment,
}

impl<'a> Label<'a> {
    pub fn new(text: &'a str, align: Alignment) -> Self {
        Self { text, align }
    }
    pub fn anchor(&self, rect: Rect) -> f32 {
        match self.align {
            Alignment::Start => rect.x,
            Alignment::Center => rect.center().0,
            Alignment::End => rect.x + rect.w,
        }
    }
    /// Measurements must include the host's current font and text scale.
    pub fn lines<E>(
        &self,
        width: f32,
        flow: TextFlow,
        measure: impl Fn(&str) -> Result<f32, E>,
    ) -> Result<Vec<Cow<'a, str>>, E> {
        match flow {
            TextFlow::Truncate => Ok(vec![fit_text_with(self.text, width, measure)?]),
            TextFlow::Wrap => wrap(self.text, width, false, measure),
        }
    }
}

pub(crate) fn wrap<E>(
    text: &str,
    width: f32,
    preserve_spaces: bool,
    measure: impl Fn(&str) -> Result<f32, E>,
) -> Result<Vec<Cow<'_, str>>, E> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut rest = paragraph;
        while !rest.is_empty() {
            let end = break_at(rest, width, &measure)?;
            let (line, tail) = split_line(rest, end, preserve_spaces);
            lines.push(Cow::Borrowed(line));
            rest = tail;
        }
        if paragraph.is_empty() {
            lines.push(Cow::Borrowed(""));
        }
    }
    Ok(lines)
}

fn split_line(rest: &str, end: usize, preserve_spaces: bool) -> (&str, &str) {
    let (line, tail) = (&rest[..end], &rest[end..]);
    match preserve_spaces {
        true => (line, tail),
        false => (line.trim_end(), tail.trim_start()),
    }
}

fn line_end(index: usize, space: usize, ch: char) -> usize {
    match (index, space) {
        (0, _) => ch.len_utf8(),
        (_, 0) => index,
        _ if ch.is_whitespace() => index,
        _ => space,
    }
}

fn break_at<E>(
    text: &str,
    width: f32,
    measure: &impl Fn(&str) -> Result<f32, E>,
) -> Result<usize, E> {
    let mut space = 0;
    for (i, ch) in text.char_indices() {
        let end = i + ch.len_utf8();
        if measure(&text[..end])? > width {
            return Ok(line_end(i, space, ch));
        }
        if ch.is_whitespace() {
            space = end;
        }
    }
    Ok(text.len())
}
