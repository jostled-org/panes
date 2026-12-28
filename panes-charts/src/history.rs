use crate::{ChartError, Domain, Sample, Value};
use std::cmp::Ordering;

#[derive(Clone, Copy, Default)]
struct Bucket {
    low: Option<usize>,
    high: Option<usize>,
    gap: Option<usize>,
    last_gap: Option<usize>,
}
impl Bucket {
    fn leaf(slot: usize, reading: Value) -> Self {
        match reading.number() {
            Some(_) => Self {
                low: Some(slot),
                high: Some(slot),
                ..Self::default()
            },
            None => Self {
                gap: Some(slot),
                last_gap: Some(slot),
                ..Self::default()
            },
        }
    }
    fn merge(self, right: Self, slots: &[Sample]) -> Self {
        let choose = |a: Option<usize>, b: Option<usize>, order: Ordering| match (a, b) {
            (Some(i), Some(j)) if compare(slots[i].value, slots[j].value) == order => Some(j),
            _ => a.or(b),
        };
        Self {
            low: choose(self.low, right.low, Ordering::Greater),
            high: choose(self.high, right.high, Ordering::Less),
            gap: self.gap.or(right.gap),
            last_gap: right.last_gap.or(self.last_gap),
        }
    }
}
fn compare(left: Value, right: Value) -> Ordering {
    match (left, right) {
        (Value::Bytes(a), Value::Bytes(b)) => a.cmp(&b),
        _ => compare_numbers(left.number(), right.number()),
    }
}

/// Host-owned fixed ring with a range minimum/maximum index. Corrections replace
/// an equal timestamp. Replaying older samples never displaces more recent data.
pub struct History {
    slots: Box<[Sample]>,
    tree: Box<[Bucket]>,
    first: usize,
    len: usize,
}
impl History {
    pub fn new(capacity: usize) -> Result<Self, ChartError> {
        let nodes = capacity.checked_mul(2).ok_or(ChartError::Capacity)?;
        if capacity == 0 || nodes > isize::MAX as usize / size_of::<Bucket>() {
            return Err(ChartError::Capacity);
        }
        let mut slots = Vec::new();
        let mut tree = Vec::new();
        slots
            .try_reserve_exact(capacity)
            .map_err(|_| ChartError::Capacity)?;
        tree.try_reserve_exact(nodes)
            .map_err(|_| ChartError::Capacity)?;
        slots.resize(capacity, Sample::gap(0.));
        tree.resize(nodes, Bucket::default());
        Ok(Self {
            slots: slots.into_boxed_slice(),
            tree: tree.into_boxed_slice(),
            first: 0,
            len: 0,
        })
    }
    pub fn retained_bytes(&self) -> usize {
        size_of_val(&*self.slots) + size_of_val(&*self.tree)
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    fn slot(&self, index: usize) -> usize {
        (self.first + index) % self.slots.len()
    }
    pub fn get(&self, index: usize) -> Option<Sample> {
        (index < self.len).then(|| self.slots[self.slot(index)])
    }
    fn bound(&self, x: f64, inclusive: bool) -> usize {
        let (mut low, mut high) = (0, self.len);
        while low < high {
            let mid = low + (high - low) / 2;
            let t = self.slots[self.slot(mid)].x;
            match t < x || (inclusive && t == x) {
                true => low = mid + 1,
                false => high = mid,
            }
        }
        low
    }
    pub fn push(&mut self, mut sample: Sample) -> Result<(), ChartError> {
        if !sample.x.is_finite() {
            return Err(ChartError::Coordinate);
        }
        sample.value = sample.value.clean();
        let mut index = self.bound(sample.x, false);
        if self.get(index).is_some_and(|old| old.x == sample.x) {
            self.write(index, sample);
            return Ok(());
        }
        if self.len == self.slots.len() && index == 0 {
            return Ok(());
        }
        if self.len == self.slots.len() {
            self.first = self.slot(1);
            self.len -= 1;
            index -= 1;
        }
        for i in (index..self.len).rev() {
            self.write(i + 1, self.slots[self.slot(i)]);
        }
        self.write(index, sample);
        self.len += 1;
        Ok(())
    }
    fn write(&mut self, index: usize, sample: Sample) {
        let slot = self.slot(index);
        self.slots[slot] = sample;
        let mut node = slot + self.slots.len();
        self.tree[node] = Bucket::leaf(slot, sample.value);
        while node > 1 {
            node /= 2;
            self.tree[node] = self.tree[node * 2].merge(self.tree[node * 2 + 1], &self.slots);
        }
    }
    fn query(&self, start: usize, end: usize) -> Bucket {
        let first = self.slot(start);
        let remaining = self.slots.len() - first;
        let count = end - start;
        let left = self.physical(first, first + count.min(remaining));
        if count <= remaining {
            return left;
        }
        left.merge(self.physical(0, count - remaining), &self.slots)
    }
    fn physical(&self, start: usize, end: usize) -> Bucket {
        let (mut left, mut right) = (start + self.slots.len(), end + self.slots.len());
        let (mut head, mut tail) = (Bucket::default(), Bucket::default());
        while left < right {
            if left % 2 == 1 {
                head = head.merge(self.tree[left], &self.slots);
                left += 1;
            }
            if right % 2 == 1 {
                right -= 1;
                tail = self.tree[right].merge(tail, &self.slots);
            }
            left /= 2;
            right /= 2;
        }
        head.merge(tail, &self.slots)
    }
    /// Retain endpoints, extrema and discontinuities in chronological order.
    /// At most seven samples per column. Use get for full-resolution inspection.
    pub fn visible(&self, range: Domain, columns: usize) -> Vec<Sample> {
        let start = self.bound(range.min, false);
        let end = self.bound(range.max, true);
        let mut out = Vec::new();
        if columns == 0 || start == end {
            return out;
        }
        if end - start <= columns.saturating_mul(2) {
            out.extend((start..end).filter_map(|i| self.get(i)));
            return out;
        }
        let mut first = start;
        for i in 1..=columns {
            let next = match i == columns {
                true => end,
                false => self
                    .bound(range.at(i as f64 / columns as f64), false)
                    .clamp(first, end),
            };
            if next > first {
                self.emit(first, next, &mut out)
            }
            first = next;
        }
        out
    }
    fn emit(&self, start: usize, end: usize, out: &mut Vec<Sample>) {
        let bucket = self.query(start, end);
        let mut indices = [
            Some(self.slot(start)),
            bucket.low,
            bucket.high,
            bucket.gap,
            bucket.last_gap,
            Some(self.slot(end - 1)),
        ];
        let index = |slot: usize| (slot + self.slots.len() - self.first) % self.slots.len();
        indices.sort_unstable_by_key(|slot| slot.map(index));
        let mut previous = None;
        for slot in indices.into_iter().flatten() {
            if previous == Some(slot) {
                continue;
            }
            let gap = previous.and_then(|prev| self.intervening_gap(index(prev), index(slot)));
            out.extend(gap);
            out.push(self.slots[slot]);
            previous = Some(slot);
        }
    }
    fn intervening_gap(&self, left: usize, right: usize) -> Option<Sample> {
        if right <= left + 1
            || self.get(left)?.value.number().is_none()
            || self.get(right)?.value.number().is_none()
        {
            return None;
        }
        self.query(left + 1, right).gap.map(|i| self.slots[i])
    }
}
fn compare_numbers(left: Option<f64>, right: Option<f64>) -> Ordering {
    match (left, right) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        _ => Ordering::Equal,
    }
}

impl History {
    /// Lazy inspection of every threshold crossing, including repeated crossings
    /// within one screen column. Gaps reset the previous state.
    pub fn crossings<'a>(
        &'a self,
        range: Domain,
        limit: crate::Threshold<'a>,
    ) -> impl Iterator<Item = Sample> + 'a {
        self.crossings_from(range, limit, 0)
    }
    pub fn crossings_from<'a>(
        &'a self,
        range: Domain,
        limit: crate::Threshold<'a>,
        byte_origin: u64,
    ) -> impl Iterator<Item = Sample> + 'a {
        let start = self.bound(range.min, false);
        let end = self.bound(range.max, true);
        let mut previous = None;
        (start..end).filter_map(move |index| {
            let p = self.get(index)?;
            let active = p.value.relative(byte_origin).map(|n| limit.active(n));
            let changed = matches!((previous,active),(Some(a),Some(b)) if a!=b);
            previous = active;
            changed.then_some(p)
        })
    }
}
