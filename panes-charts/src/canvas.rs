use crate::{Mark, Scene, Shape};
use femtovg::{Baseline, Canvas, Color, ErrorKind, FontId, Paint, Path, Renderer};
use panes_femtovg::{Clip, with_clip};

impl Scene {
    pub fn draw(&self, canvas: &mut Canvas<impl Renderer>, font: FontId) -> Result<(), ErrorKind> {
        for group in self.marks.chunk_by(|a, b| a.clip == b.clip) {
            let r = group[0].clip;
            with_clip(canvas, &r, Clip::Rect, |canvas| {
                canvas.translate(-r.x, -r.y);
                group
                    .iter()
                    .try_for_each(|mark| draw(canvas, font, self.font_size, mark))
            })?;
        }
        Ok(())
    }
}
fn draw(
    canvas: &mut Canvas<impl Renderer>,
    font: FontId,
    size: f32,
    mark: &Mark,
) -> Result<(), ErrorKind> {
    let [red, green, blue] = mark.color;
    let mut paint = Paint::color(Color::rgb(red, green, blue));
    let mut path = Path::new();
    match &mark.shape {
        Shape::Line(a, b) => {
            path.move_to(a.x, a.y);
            path.line_to(b.x, b.y);
            paint.set_line_width(1.5);
            canvas.stroke_path(&path, &paint);
            return Ok(());
        }
        Shape::Box(r) => path.rect(r.x, r.y, r.w, r.h),
        Shape::Dot(p, r) => path.circle(p.x, p.y, *r),
        Shape::Polygon(points) => {
            path.move_to(points[0].x, points[0].y);
            for p in points.iter().skip(1) {
                path.line_to(p.x, p.y);
            }
            path.close()
        }
        Shape::Text(p, text) => {
            paint.set_font(&[font]);
            paint.set_font_size(size);
            paint.set_text_baseline(Baseline::Middle);
            canvas.fill_text(p.x, p.y, text.as_ref(), &paint)?;
            return Ok(());
        }
    }
    canvas.fill_path(&path, &paint);
    Ok(())
}
