use crate::{Mark, Scene, Shape};
use std::fmt::Write;

fn escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
impl Scene {
    /// Nested SVG viewports clip each layer without global IDs or collisions between charts.
    pub fn svg(&self) -> String {
        let r = self.bounds;
        let mut html = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" role="group" tabindex="0" aria-label="{}" width="100%" height="100%" preserveAspectRatio="none" viewBox="{} {} {} {}" font-size="{}"><title>{}</title><desc>{}</desc>"#,
            escape(&self.title),
            r.x,
            r.y,
            r.w,
            r.h,
            self.font_size,
            escape(&self.title),
            escape(&self.summary)
        );
        let mut last = None;
        for mark in &self.marks {
            let clip = mark.clip;
            if last != Some(clip) {
                close(&mut html, last.is_some());
                write!(html,r#"<svg x="{0}" y="{1}" width="{2}" height="{3}" viewBox="{0} {1} {2} {3}" overflow="hidden">"#,clip.x,clip.y,clip.w,clip.h).ok();
                last = Some(clip);
            }
            element(&mut html, mark);
        }
        close(&mut html, last.is_some());
        html.push_str("</svg>");
        html
    }
}
fn element(html: &mut String, mark: &Mark) {
    let [red, green, blue] = mark.color;
    let color = format!("#{red:02x}{green:02x}{blue:02x}");
    match &mark.shape {
        Shape::Line(a, b) => write!(
            html,
            r#"<line stroke="{color}" stroke-width="1.5" x1="{}" y1="{}" x2="{}" y2="{}"/>"#,
            a.x, a.y, b.x, b.y
        ),
        Shape::Box(r) => write!(
            html,
            r#"<rect fill="{color}" x="{}" y="{}" width="{}" height="{}"/>"#,
            r.x, r.y, r.w, r.h
        ),
        Shape::Dot(p, r) => write!(
            html,
            r#"<circle fill="{color}" cx="{}" cy="{}" r="{r}"/>"#,
            p.x, p.y
        ),
        Shape::Text(p, text) => write!(
            html,
            r#"<text fill="{color}" x="{}" y="{}" dominant-baseline="central">{}</text>"#,
            p.x,
            p.y,
            escape(text)
        ),
        Shape::Polygon(points) => {
            write!(html, r#"<polygon fill="{color}" points=""#).ok();
            for p in points {
                write!(html, "{},{} ", p.x, p.y).ok();
            }
            html.write_str("\"/>")
        }
    }
    .ok();
}
fn close(html: &mut String, open: bool) {
    if open {
        html.push_str("</svg>")
    }
}
