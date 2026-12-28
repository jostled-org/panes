use std::ops::Range;

/// Clamp scrolling at both ends and fill the viewport after a result count change.
pub fn window(total: usize, start: usize, rows: usize) -> Range<usize> {
    let first = start.min(total.saturating_sub(rows));
    first..first + rows.min(total)
}
