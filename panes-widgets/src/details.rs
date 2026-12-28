use crate::fit_text_with;
use std::borrow::Cow;

pub struct Detail<'a> {
    pub name: &'a str,
    pub label: Cow<'a, str>,
    pub value: Cow<'a, str>,
    pub value_x: f32,
}

/// Use one shared label column capped at half of the available width.
pub fn key_values<'a, E>(
    pairs: &[(&'a str, Option<&'a str>)],
    width: f32,
    measure: impl Fn(&str) -> Result<f32, E>,
) -> Result<Vec<Detail<'a>>, E> {
    let widest = pairs
        .iter()
        .try_fold(0_f32, |max, (name, _)| Ok(max.max(measure(name)?)))?;
    let gap = measure(" ")?;
    let value_x = (widest + gap).min(width * 0.5);
    pairs
        .iter()
        .map(|&(name, raw)| {
            let text = match raw {
                Some(value) if !value.is_empty() => value,
                _ => "—",
            };
            Ok(Detail {
                name,
                label: fit_text_with(name, value_x - gap, &measure)?,
                value: fit_text_with(text, width - value_x, &measure)?,
                value_x,
            })
        })
        .collect()
}
