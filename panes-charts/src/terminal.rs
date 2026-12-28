use crate::{Color, Item, Mark, Point, Scene, Shape, Target, Value};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color as Ink, Style},
};

struct Cells {
    panel: Rect,
    bounds: panes::Rect,
}
impl Cells {
    fn pos(&self, p: Point) -> (u16, u16) {
        let r = self.bounds;
        let a = self.panel;
        let x = ((p.x - r.x) / r.w * f32::from(a.width)) as u16;
        let y = ((p.y - r.y) / r.h * f32::from(a.height)) as u16;
        (
            a.x.saturating_add(x).min(a.right().saturating_sub(1)),
            a.y.saturating_add(y).min(a.bottom().saturating_sub(1)),
        )
    }
    fn point(&self, column: u16, row: u16) -> Point {
        let a = self.panel;
        let r = self.bounds;
        Point::new(
            r.x + (f32::from(column - a.x) + 0.5) * r.w / f32::from(a.width),
            r.y + (f32::from(row - a.y) + 0.5) * r.h / f32::from(a.height),
        )
    }
    fn area(&self, r: panes::Rect) -> Rect {
        let (x, y) = self.pos(Point::new(r.x, r.y));
        let (right, bottom) =
            self.pos(Point::new((r.x + r.w).next_down(), (r.y + r.h).next_down()));
        Rect::new(
            x,
            y,
            right.saturating_sub(x) + 1,
            bottom.saturating_sub(y) + 1,
        )
    }
}
impl Scene {
    /// Use the same rounded cell boundaries for pointer input and painting.
    pub fn terminal_hit(&self, panel: Rect, column: u16, row: u16) -> Option<&Target> {
        if !panel.contains((column, row).into()) {
            return None;
        }
        let cells = Cells {
            panel,
            bounds: self.bounds,
        };
        let p = cells.point(column, row);
        self.targets
            .iter()
            .rev()
            .find(|t| cells.pos(t.anchor) == (column, row))
            .or_else(|| self.hit(p))
    }
    pub fn terminal(&self, panel: Rect, buffer: &mut Buffer) {
        if panel.is_empty() || self.bounds.area() == 0. {
            return;
        }
        let cells = Cells {
            panel,
            bounds: self.bounds,
        };
        for mark in &self.marks {
            let clip = cells.area(mark.clip).intersection(buffer.area);
            if !clip.is_empty() {
                raster(&cells, buffer, clip, mark)
            }
        }
        for target in &self.targets {
            let glyph = match (target.id, target.value) {
                (Item::Event(_), _) => "!",
                (_, Value::Missing) => "×",
                (_, Value::Unavailable) => "–",
                (_, Value::Stale(_)) => "○",
                _ => continue,
            };
            symbol(
                buffer,
                panel,
                cells.pos(target.anchor),
                glyph,
                self.theme.text,
            )
        }
        if let Some(t) = self.selected() {
            symbol(buffer, panel, cells.pos(t.anchor), "◆", self.theme.emphasis)
        }
    }
}
fn ink([r, g, b]: Color) -> Ink {
    Ink::Rgb(r, g, b)
}
fn symbol(buf: &mut Buffer, clip: Rect, cell: (u16, u16), glyph: &str, color: Color) {
    if clip.contains(cell.into()) && buf.area.contains(cell.into()) {
        buf[cell].set_symbol(glyph).set_fg(ink(color));
    }
}
fn raster(cells: &Cells, buf: &mut Buffer, clip: Rect, mark: &Mark) {
    let color = mark.color;
    match &mark.shape {
        Shape::Text(p, text) => label(buf, clip, cells.pos(*p), text, color),
        Shape::Box(r) => {
            let area = cells.area(*r).intersection(clip);
            for cell in area.positions() {
                buf[cell].set_symbol(" ").set_bg(ink(color));
            }
        }
        Shape::Polygon(poly) => {
            for pos in clip
                .positions()
                .filter(|pos| inside(cells.point(pos.x, pos.y), poly))
            {
                buf[pos].set_bg(ink(color));
            }
        }
        Shape::Dot(p, _) => symbol(buf, clip, cells.pos(*p), "•", color),
        Shape::Line(a, b) => {
            let (x, y) = cells.pos(*a);
            let (right, bottom) = cells.pos(*b);
            let count = x.abs_diff(right).max(y.abs_diff(bottom)).max(1);
            for i in 0..=count {
                let f = f32::from(i) / f32::from(count);
                let position = Point::new(a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f);
                symbol(buf, clip, cells.pos(position), "·", color);
            }
        }
    }
}
fn inside(p: Point, points: &[Point]) -> bool {
    let mut odd = false;
    for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            odd = !odd
        }
    }
    odd
}
fn label(buf: &mut Buffer, clip: Rect, cell: (u16, u16), text: &str, color: Color) {
    let (x, y) = cell;
    if clip.contains(cell.into()) {
        buf.set_stringn(
            x,
            y,
            text,
            usize::from(clip.right() - x),
            Style::new().fg(ink(color)),
        );
    }
}
