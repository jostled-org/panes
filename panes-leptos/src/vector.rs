use crate::charts::{Presentation, color};
use leptos::{prelude::*, svg};
use panes_charts::{Mark, Scene, Shape};
use std::fmt::Write;

fn bounds(rect: panes::Rect) -> String {
    format!("{} {} {} {}", rect.x, rect.y, rect.w, rect.h)
}
pub fn vector(scene: Presentation) -> AnyView {
    svg::svg()
        .attr("width", "100%")
        .attr("height", "100%")
        .attr("aria-hidden", "true")
        .attr("viewBox", move || scene.with(|s| bounds(s.bounds)))
        .attr("preserveAspectRatio", "none")
        .attr("font-size", move || scene.with(|s| s.font_size.to_string()))
        .child(move || scene.with(|s| layers(s)))
        .into_any()
}
fn layers(scene: &Scene) -> Vec<AnyView> {
    scene
        .marks
        .chunk_by(|a, b| a.clip == b.clip)
        .map(|chunk| {
            let r = chunk[0].clip;
            svg::svg()
                .attr("x", r.x)
                .attr("y", r.y)
                .attr("width", r.w)
                .attr("height", r.h)
                .attr("viewBox", bounds(r))
                .attr("overflow", "hidden")
                .child(chunk.iter().map(mark).collect_view())
                .into_any()
        })
        .collect()
}
fn mark(mark: &Mark) -> AnyView {
    let ink = color(mark.color);
    match &mark.shape {
        Shape::Line(a, b) => svg::line()
            .attr("x1", a.x)
            .attr("x2", b.x)
            .attr("y1", a.y)
            .attr("y2", b.y)
            .attr("stroke", ink)
            .attr("stroke-width", "1.5")
            .into_any(),
        Shape::Box(r) => svg::rect()
            .attr("x", r.x)
            .attr("y", r.y)
            .attr("width", r.w)
            .attr("height", r.h)
            .attr("fill", ink)
            .into_any(),
        Shape::Dot(p, r) => svg::circle()
            .attr("cx", p.x)
            .attr("cy", p.y)
            .attr("r", *r)
            .attr("fill", ink)
            .into_any(),
        Shape::Text(p, text) => svg::text()
            .attr("x", p.x)
            .attr("y", p.y)
            .attr("fill", ink)
            .attr("dominant-baseline", "central")
            .child(text.to_string())
            .into_any(),
        Shape::Polygon(poly) => {
            let mut points = String::new();
            for point in poly {
                write!(points, "{},{} ", point.x, point.y).ok();
            }
            svg::polygon()
                .attr("points", points)
                .attr("fill", ink)
                .into_any()
        }
    }
}
