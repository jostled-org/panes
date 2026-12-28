use crate::fit_text_with;
use crate::fitting::{fitting_end, mark_overflow};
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
    /// Wrap at most this many lines. Mark hidden lines with an ellipsis when it fits.
    Clamp(usize),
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
    /// Prefix widths must be nondecreasing for the line-break search.
    pub fn lines<E>(
        &self,
        width: f32,
        flow: TextFlow,
        measure: impl Fn(&str) -> Result<f32, E>,
    ) -> Result<Vec<Cow<'a, str>>, E> {
        match flow {
            TextFlow::Truncate => Ok(vec![fit_text_with(self.text, width, measure)?]),
            TextFlow::Wrap => wrap(self.text, width, false, usize::MAX, measure),
            TextFlow::Clamp(limit) => wrap(self.text, width, false, limit, measure),
        }
    }
}

pub(crate) fn editor_lines<E>(
    text: &str,
    width: f32,
    measure: impl Fn(&str) -> Result<f32, E>,
) -> Result<Vec<Cow<'_, str>>, E> {
    wrap(text, width, true, usize::MAX, measure)
}

fn wrap<E>(
    text: &str,
    width: f32,
    preserve_spaces: bool,
    limit: usize,
    measure: impl Fn(&str) -> Result<f32, E>,
) -> Result<Vec<Cow<'_, str>>, E> {
    let mut lines = Vec::new();
    if limit == 0 {
        return Ok(lines);
    }
    let mut paragraphs = text.split('\n');
    let mut rest = paragraphs.next();
    while let Some(text) = rest {
        let end = break_at(text, width, &measure)?;
        let (line, tail) = (&text[..end], &text[end..]);
        let (line, tail) = match preserve_spaces {
            true => (line, tail),
            false => (line.trim_end(), tail.trim_start()),
        };
        rest = match tail.is_empty() {
            true => paragraphs.next(),
            false => Some(tail),
        };
        if lines.len() + 1 == limit && rest.is_some() {
            lines.push(mark_overflow(line, width, &measure)?);
            break;
        }
        lines.push(Cow::Borrowed(line));
    }
    Ok(lines)
}

fn break_at<E>(
    text: &str,
    width: f32,
    measure: &impl Fn(&str) -> Result<f32, E>,
) -> Result<usize, E> {
    // Grow locally so narrow lines never measure the entire remaining paragraph.
    let mut low = 0;
    while low < text.len() {
        let probe = text.ceil_char_boundary((low * 2).clamp(1, text.len()));
        if measure(&text[..probe])? > width {
            let high = text.floor_char_boundary(probe - 1);
            let end = fitting_end(text, low, high, |prefix| Ok(measure(prefix)? <= width))?;
            return Ok(word_break(text, end));
        }
        low = probe;
    }
    Ok(text.len())
}

fn word_break(text: &str, end: usize) -> usize {
    if end == 0 {
        return text.ceil_char_boundary(1);
    }
    if text[end..].starts_with(char::is_whitespace) {
        return end;
    }
    match text[..end].rfind(char::is_whitespace) {
        Some(index) => text.ceil_char_boundary(index + 1),
        None => end,
    }
}
