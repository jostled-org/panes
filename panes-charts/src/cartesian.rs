use crate::{
    data::{Data, Entry, Row, spacing},
    model::blend,
    *,
};
use panes::Rect;

#[derive(Clone, Copy)]
struct Band {
    width: f32,
    offset: f32,
}
impl Scene {
    pub(crate) fn cartesian(
        &mut self,
        c: &Chart<'_>,
        data: &Data<'_>,
        labels: &impl Labels,
    ) -> bool {
        let mut visible = false;
        let span = match self.horizontal {
            true => self.plot.h,
            false => self.plot.w,
        };
        let group = (spacing(&data.xs) / self.x.span()).min(1.) as f32 * span * 0.8;
        for (i, row) in data.rows.iter().enumerate() {
            let band = match c.kind {
                Kind::Bar(_) => {
                    let width = group / data.rows.len() as f32;
                    Band {
                        width,
                        offset: width * (i as f32 + 0.5) - group * 0.5,
                    }
                }
                _ => Band {
                    width: group,
                    offset: 0.,
                },
            };
            visible |= self.draw_row(row, band, c, labels);
        }
        visible
    }
    fn draw_row(&mut self, row: &Row<'_>, band: Band, c: &Chart<'_>, labels: &impl Labels) -> bool {
        let s = row.series;
        let color = self.theme.color(s.id);
        let mut visible = matches!(
            c.kind,
            Kind::Line
                | Kind::Sparkline
                | Kind::Area { .. }
                | Kind::Stacked {
                    style: Stack::Areas,
                    ..
                }
        ) && self.connections(row, color, c.kind);
        for &p in &row.entries {
            if !self.x.contains(p.x) {
                continue;
            }
            let mut anchor = self.project(p.x, p.end.clamp(self.y.min, self.y.max));
            let zone = match (p.value.number(), c.kind) {
                (None, _) => {
                    anchor = self.project(p.x, self.y.at(0.5));
                    Zone::Near(6.)
                }
                (
                    _,
                    Kind::Bar(_)
                    | Kind::Stacked {
                        style: Stack::Bars, ..
                    },
                ) => {
                    visible |= p.base.min(p.end) <= self.y.max && p.base.max(p.end) >= self.y.min;
                    self.bar(p, band, &mut anchor, color)
                }
                _ => {
                    visible |= self.y.contains(p.end);
                    self.mark(Shape::Dot(self.project(p.x, p.end), 1.8), color);
                    Zone::Near(7.)
                }
            };
            self.quality(anchor, p.value);
            let description = format!(
                "{} · {} · {}",
                s.name,
                c.label(p.x, labels),
                c.describe(p.value, labels)
            );
            self.add(Target {
                id: Item::Sample(s.id, p.x),
                anchor,
                x: p.x,
                value: p.value,
                zone,
                description: description.into_boxed_str(),
            });
        }
        visible
    }
    fn connections(&mut self, row: &Row<'_>, color: Color, kind: Kind<'_>) -> bool {
        let mut visible = false;
        for pair in row.entries.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if b.x < self.x.min
                || a.x > self.x.max
                || a.value.number().is_none()
                || b.value.number().is_none()
            {
                continue;
            }
            let start = interpolate(a, b, a.x.max(self.x.min));
            let end = interpolate(a, b, b.x.min(self.x.max));
            if self.intersects(start, end, kind) {
                visible = true;
                self.connection(start, end, self.project(end.x, end.end), color, kind);
            }
        }
        visible
    }
    fn intersects(&self, start: Entry, end: Entry, kind: Kind) -> bool {
        let mut low = start.end.min(end.end);
        let mut high = start.end.max(end.end);
        if filled(kind) {
            low = low.min(start.base).min(end.base);
            high = high.max(start.base).max(end.base);
        }
        low <= self.y.max && high >= self.y.min
    }
    fn connection(&mut self, a: Entry, p: Entry, end: Point, color: Color, kind: Kind) {
        let start = self.project(a.x, a.end);
        if filled(kind) {
            let poly = [
                start,
                end,
                self.project(p.x, p.base),
                self.project(a.x, a.base),
            ];
            self.mark(
                Shape::Polygon(Box::new(poly)),
                blend(self.theme.background, color, 0.45),
            )
        }
        self.line(start, end, color);
    }
    fn bar(&mut self, p: Entry, band: Band, anchor: &mut Point, color: Color) -> Zone {
        let base = self.project(p.x, p.base.clamp(self.y.min, self.y.max));
        let r = match self.horizontal {
            true => {
                anchor.y += band.offset;
                Rect {
                    x: base.x.min(anchor.x),
                    y: anchor.y - band.width * 0.5,
                    w: (base.x - anchor.x).abs().max(1.),
                    h: band.width,
                }
            }
            false => {
                anchor.x += band.offset;
                Rect {
                    x: anchor.x - band.width * 0.5,
                    y: base.y.min(anchor.y),
                    w: band.width,
                    h: (base.y - anchor.y).abs().max(1.),
                }
            }
        };
        *anchor = Point::new(r.center().0, r.center().1);
        self.mark(Shape::Box(r), color);
        Zone::Box(r)
    }
}
fn filled(kind: Kind<'_>) -> bool {
    matches!(
        kind,
        Kind::Area { .. }
            | Kind::Stacked {
                style: Stack::Areas,
                ..
            }
    )
}

fn interpolate(a: Entry, b: Entry, position: f64) -> Entry {
    if position == a.x {
        return a;
    }
    if position == b.x {
        return b;
    }
    let t = (position - a.x) / (b.x - a.x);
    Entry {
        x: position,
        base: a.base * (1. - t) + b.base * t,
        end: a.end * (1. - t) + b.end * t,
        ..a
    }
}
