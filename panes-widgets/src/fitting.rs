use std::borrow::Cow;

/// After gutters and marks, give a long value at least two fifths of the text area.
#[cfg(any(feature = "femtovg", feature = "ratatui", feature = "egui"))]
pub(crate) fn value_width(available: f32, name: f32, value: f32) -> f32 {
    value.min((available - name).max(available * 0.4))
}

#[cfg(any(feature = "ratatui", feature = "egui"))]
pub(crate) fn fit_infallible(
    text: &str,
    width: f32,
    measure: impl Fn(&str) -> f32,
) -> Cow<'_, str> {
    let Ok(fitted) = fit_text_with(text, width, |s| {
        Ok::<_, std::convert::Infallible>(measure(s))
    });
    fitted
}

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
    let end = fitting_end(text, 0, text.len(), |prefix| {
        Ok(measure(prefix)? <= available)
    })?;
    Ok(Cow::Owned(ellipsized(&text[..end])))
}

fn ellipsized(text: &str) -> String {
    let mut result = String::with_capacity(text.len() + '…'.len_utf8());
    set_ellipsis(&mut result, text);
    result
}

fn set_ellipsis(result: &mut String, text: &str) {
    result.clear();
    result.push_str(text.trim_end());
    result.push('…');
}

/// A later line is hidden even if the entire visible line fits.
pub(crate) fn mark_overflow<'a, E>(
    line: &'a str,
    width: f32,
    measure: &impl Fn(&str) -> Result<f32, E>,
) -> Result<Cow<'a, str>, E> {
    let mut candidate = ellipsized(line);
    if measure(&candidate)? <= width {
        return Ok(Cow::Owned(candidate));
    }
    if measure("…")? > width {
        return Ok(Cow::Borrowed(""));
    }
    let end = fitting_end(line, 0, line.len(), |prefix| {
        set_ellipsis(&mut candidate, prefix);
        Ok(measure(&candidate)? <= width)
    })?;
    set_ellipsis(&mut candidate, &line[..end]);
    Ok(Cow::Owned(candidate))
}

/// Search inclusive UTF-8 boundaries, with a known fitting lower bound.
pub(crate) fn fitting_end<E>(
    text: &str,
    mut low: usize,
    mut high: usize,
    mut fits: impl FnMut(&str) -> Result<bool, E>,
) -> Result<usize, E> {
    while low < high {
        let middle = text.ceil_char_boundary(low + (high - low).div_ceil(2));
        match fits(&text[..middle])? {
            true => low = middle,
            false => high = text.floor_char_boundary(middle - 1),
        }
    }
    Ok(low)
}
