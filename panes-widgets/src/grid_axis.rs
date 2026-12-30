use crate::{Key, VirtualGridError, window};
use std::{collections::BTreeMap, ops::Range};

/// Coordinates along one axis, including its pinned leading strip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Track {
    pub origin: f32,
    pub start: f32,
    pub end: f32,
    extent: f32,
}
impl Track {
    pub fn new(
        origin: f32,
        span: f32,
        header: f32,
        extent: f32,
        axis: &'static str,
    ) -> Result<Self, VirtualGridError> {
        let end = origin + span;
        if !origin.is_finite() || !span.is_finite() || span < 0. || !end.is_finite() {
            return Err(VirtualGridError::InvalidBounds(axis));
        }
        if !header.is_finite() || header < 0. {
            return Err(VirtualGridError::InvalidHeader(axis));
        }
        if !extent.is_finite() || extent <= 0. {
            return Err(VirtualGridError::InvalidCell(axis));
        }
        Ok(Self {
            origin,
            start: origin + header.min(span),
            end,
            extent,
        })
    }
    fn capacity(self) -> f64 {
        (f64::from(self.end) - f64::from(self.start)) / f64::from(self.extent)
    }
    fn edge(self, offset: usize) -> f32 {
        (f64::from(self.start) + offset as f64 * f64::from(self.extent)) as f32
    }
    pub fn strip(self) -> (f32, f32) {
        (self.origin, self.start - self.origin)
    }
    pub fn span(self) -> (f32, f32) {
        (self.start, self.end - self.start)
    }
    fn slot(self, offset: usize) -> (f32, f32) {
        let low = self.edge(offset);
        (low, self.edge(offset + 1).min(self.end) - low)
    }
    pub fn offset(self, point: f32) -> Option<usize> {
        if !(self.start..self.end).contains(&point) {
            return None;
        }
        let candidate =
            ((f64::from(point) - f64::from(self.start)) / f64::from(self.extent)) as usize;
        [
            candidate,
            candidate.saturating_add(1),
            candidate.saturating_sub(1),
        ]
        .into_iter()
        .find(|&i| i < usize::MAX && (self.edge(i)..self.edge(i + 1)).contains(&point))
    }
}

pub(crate) struct Axis {
    keys: Box<[Key]>,
    positions: BTreeMap<Key, usize>,
    pub track: Track,
    pub first: usize,
}
impl Axis {
    pub fn new(
        keys: &[Key],
        track: Track,
        duplicate: fn(Key) -> VirtualGridError,
    ) -> Result<Self, VirtualGridError> {
        let mut positions = BTreeMap::new();
        for (index, &key) in keys.iter().enumerate() {
            if positions.insert(key, index).is_some() {
                return Err(duplicate(key));
            }
        }
        Ok(Self {
            keys: keys.into(),
            positions,
            track,
            first: 0,
        })
    }
    pub fn len(&self) -> usize {
        self.keys.len()
    }
    pub fn key(&self, index: usize) -> Option<Key> {
        self.keys.get(index).copied()
    }
    pub fn position(&self, key: Key) -> Option<usize> {
        self.positions.get(&key).copied()
    }
    pub fn page(&self) -> usize {
        // A fractional extent can round up to the exact painted edge.
        let capacity = self.track.capacity();
        let candidate = capacity.ceil() as usize;
        match self.track.edge(candidate) <= self.track.end {
            true => candidate.max(1),
            false => (capacity.floor() as usize).max(1),
        }
    }
    pub fn scroll(&mut self, first: usize) {
        self.first = window(self.len(), first, self.page()).start;
    }
    pub fn visible(&self) -> Range<usize> {
        let count = self.track.capacity().ceil() as usize;
        let end = self.first.saturating_add(count).min(self.len());
        match end > self.first && self.track.edge(end - self.first - 1) >= self.track.end {
            true => self.first..end - 1,
            false => self.first..end,
        }
    }
    pub fn reveal(&mut self, index: usize) {
        let first = index.saturating_sub(self.page() - 1);
        self.scroll(self.first.clamp(first, index));
    }
    pub fn restore(&mut self, old: &Self) {
        let anchor = old.key(old.first).and_then(|key| self.position(key));
        self.scroll(match anchor {
            Some(index) => index,
            None => old.first,
        });
    }
    pub fn resize(&mut self, track: Track) {
        self.track = track;
        self.scroll(self.first);
    }
    pub fn slot(&self, index: usize) -> (f32, f32) {
        self.track.slot(index - self.first)
    }
    pub fn hit(&self, point: f32) -> Option<Key> {
        let index = self.first.checked_add(self.track.offset(point)?)?;
        self.key(index)
    }
}
