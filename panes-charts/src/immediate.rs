use crate::{Mark, Point, Scene, Shape};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, pos2, vec2};

fn rect(r: panes::Rect) -> Rect {
    Rect::from_min_size(pos2(r.x, r.y), vec2(r.w, r.h))
}
fn position(p: &Point) -> Pos2 {
    pos2(p.x, p.y)
}
impl Scene {
    pub fn paint(&self, painter: &Painter) {
        for mark in &self.marks {
            paint(
                &painter.with_clip_rect(rect(mark.clip)),
                mark,
                self.font_size,
            )
        }
    }
}
fn paint(painter: &Painter, mark: &Mark, size: f32) {
    let [red, green, blue] = mark.color;
    let color = Color32::from_rgb(red, green, blue);
    match &mark.shape {
        Shape::Line(a, b) => {
            painter.line_segment([position(a), position(b)], (1.5, color));
        }
        Shape::Box(r) => {
            painter.rect_filled(rect(*r), 0., color);
        }
        Shape::Dot(p, r) => {
            painter.circle_filled(position(p), *r, color);
        }
        Shape::Polygon(points) => {
            painter.add(egui::Shape::convex_polygon(
                points.iter().map(position).collect(),
                color,
                Stroke::NONE,
            ));
        }
        Shape::Text(p, text) => {
            painter.text(
                position(p),
                Align2::LEFT_CENTER,
                text.as_ref(),
                FontId::proportional(size),
                color,
            );
        }
    }
}
