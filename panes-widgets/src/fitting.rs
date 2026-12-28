use std::borrow::Cow;

/// Fit a label using the host’s measurement callback. Preserve UTF-8 boundaries.
pub fn fit_text_with<E>(
    text: &str,
    width: f32,
    measure: impl Fn(&str) -> Result<f32, E>,
) -> Result<Cow<'_, str>, E> {
    if measure(text)? <= width {
        return Ok(Cow::Borrowed(text));
    }
    let available = width - measure("…")?;
    if available <= 0.0 {
        return Ok(Cow::Borrowed(""));
    }
    let mut low = 0;
    let mut high = text.len();
    while low < high {
        let middle = text.ceil_char_boundary(low + (high - low).div_ceil(2));
        match measure(&text[..middle])? <= available {
            true => low = middle,
            false => high = text.floor_char_boundary(middle - 1),
        }
    }
    let mut shortened = String::from(text[..low].trim_end());
    shortened.push('…');
    Ok(Cow::Owned(shortened))
}
