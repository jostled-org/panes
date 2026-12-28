use crate::{Axis, Chart, ChartError, Domain, Kind, Sample, Series, Value};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(crate) struct Entry {
    pub x: f64,
    pub value: Value,
    pub base: f64,
    pub end: f64,
}
pub(crate) struct Row<'a> {
    pub series: Series<'a>,
    pub entries: Vec<Entry>,
}
pub(crate) struct Data<'a> {
    pub rows: Vec<Row<'a>>,
    pub xs: Vec<f64>,
    pub x: Domain,
    pub y: Domain,
}

fn ordered(series: Series<'_>) -> Result<Vec<Sample>, ChartError> {
    let mut points = series.samples.to_vec();
    if points.iter().any(|p| !p.x.is_finite()) {
        return Err(ChartError::Coordinate);
    }
    for point in points.iter_mut().filter(|p| p.x == 0.) {
        point.x = 0.;
    }
    points.reverse();
    points.sort_by(|a, b| a.x.total_cmp(&b.x));
    points.dedup_by(|a, b| a.x == b.x);
    Ok(points)
}
fn row<'a>(s: Series<'a>, chart: &Chart<'a>) -> Result<Row<'a>, ChartError> {
    let base = match chart.kind {
        Kind::Area { baseline } => baseline,
        _ => 0.,
    };
    if !base.is_finite() {
        return Err(ChartError::Coordinate);
    }
    let mut entries = Vec::with_capacity(s.samples.len());
    for sample in ordered(s)? {
        let x = sample.x;
        if matches!(chart.axis,Axis::Categories(names) if x<0. || x.fract()!=0. || x>=names.len() as f64)
        {
            return Err(ChartError::Category(x));
        }
        let value = sample.value.clean();
        let end = match chart.coordinate(value) {
            Some(v) => v,
            None => base,
        };
        entries.push(Entry {
            x,
            value,
            base,
            end,
        });
    }
    Ok(Row { series: s, entries })
}
impl Row<'_> {
    pub fn at(&self, x: f64) -> Option<Entry> {
        self.entries
            .binary_search_by(|p| p.x.total_cmp(&x))
            .ok()
            .map(|i| self.entries[i])
    }
}
impl<'a> Data<'a> {
    pub fn prepare(chart: &Chart<'a>) -> Result<Self, ChartError> {
        let mut keys = BTreeSet::new();
        let mut rows = Vec::new();
        for &s in chart.series {
            if !keys.insert(s.id) {
                return Err(ChartError::Duplicate(s.id));
            }
            if !s.hidden {
                rows.push(row(s, chart)?)
            }
        }
        let mut xs: Vec<_> = rows
            .iter()
            .flat_map(|r| r.entries.iter().map(|p| p.x))
            .collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        if let Axis::Categories(names) = chart.axis {
            xs = (0..names.len()).map(|i| i as f64).collect()
        }
        if let Kind::Stacked { percent, .. } = chart.kind {
            stack(&mut rows, &xs, percent)?
        }
        let x = x_domain(chart, &xs)?;
        let y = y_domain(chart, &rows)?;
        Ok(Self { rows, xs, x, y })
    }
}
fn x_domain(chart: &Chart<'_>, xs: &[f64]) -> Result<Domain, ChartError> {
    match chart.kind {
        Kind::Selector(view) => return Ok(view.history()),
        Kind::Topology { nodes, .. } => return Domain::auto(nodes.iter().map(|n| n.x)),
        _ => {}
    }
    if let Some(d) = chart.x_range {
        return Ok(d);
    }
    let domain = Domain::auto(xs.iter().copied())?;
    if xs.len() < 2 {
        return Ok(domain);
    }
    match chart.kind {
        Kind::Heatmap
        | Kind::Bar(_)
        | Kind::Stacked {
            style: crate::Stack::Bars,
            ..
        } => {
            let padding = spacing(xs) * 0.5;
            Domain::new(domain.start() - padding, domain.end() + padding)
        }
        _ => Ok(domain),
    }
}
pub(crate) fn spacing(xs: &[f64]) -> f64 {
    if xs.len() < 2 {
        return 1.;
    }
    xs.windows(2)
        .map(|pair| pair[1] - pair[0])
        .fold(f64::INFINITY, f64::min)
}
fn y_domain(chart: &Chart<'_>, rows: &[Row<'_>]) -> Result<Domain, ChartError> {
    match chart.kind {
        Kind::Gauge { range, .. } => return Ok(range),
        Kind::Topology { nodes, .. } => return Domain::auto(nodes.iter().map(|n| n.y)),
        _ => {}
    }
    if let Some(d) = chart.y_range {
        return Ok(d);
    }
    let include_base = matches!(
        chart.kind,
        Kind::Area { .. } | Kind::Bar(_) | Kind::Stacked { .. }
    );
    let values = rows
        .iter()
        .flat_map(|r| r.entries.iter())
        .filter(|p| p.value.number().is_some())
        .flat_map(|p| std::iter::once(p.end).chain(include_base.then_some(p.base)));
    Domain::auto(values)
}
fn stack(rows: &mut [Row<'_>], xs: &[f64], percent: bool) -> Result<(), ChartError> {
    let mut totals = vec![[0.; 2]; xs.len()];
    for p in rows.iter().flat_map(|r| &r.entries) {
        let i = xs
            .binary_search_by(|x| x.total_cmp(&p.x))
            .map_err(|_| ChartError::Coordinate)?;
        totals[i][usize::from(p.end < 0.)] += p.end.abs();
    }
    let mut sums = vec![[0.; 2]; xs.len()];
    for p in rows.iter_mut().flat_map(|r| &mut r.entries) {
        let i = xs
            .binary_search_by(|x| x.total_cmp(&p.x))
            .map_err(|_| ChartError::Coordinate)?;
        let side = usize::from(p.end < 0.);
        let total = totals[i][side];
        if !total.is_finite() {
            return Err(ChartError::Domain(0., total));
        }
        p.base = sums[i][side];
        if percent && total > 0. {
            p.end = p.end / total * 100.
        }
        p.end += p.base;
        sums[i][side] = p.end;
    }
    Ok(())
}
