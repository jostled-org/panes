use crate::{
    Viewport,
    charts::{ChartEvent, Presentation, color},
};
use leptos::{html, prelude::*};
use panes_charts::{Mark, Scene, Shape};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d as Context, HtmlCanvasElement};

pub fn bitmap(
    scene: Presentation,
    viewport: RwSignal<Viewport>,
    send: Callback<ChartEvent>,
) -> AnyView {
    let node = NodeRef::<html::Canvas>::new();
    Effect::new(move |_| {
        let canvas = node.get()?;
        let size = viewport.get();
        if let Err(e) = scene.with(|s| draw(&canvas, size, s)) {
            send.run(ChartEvent::Failure(format!("{e:?}")))
        }
        Some(())
    });
    view! {<canvas node_ref=node aria-hidden="true"></canvas>}.into_any()
}
fn draw(canvas: &HtmlCanvasElement, size: Viewport, s: &Scene) -> Result<(), JsValue> {
    let r = s.bounds;
    if size.width <= 0. || size.height <= 0. || r.w <= 0. || r.h <= 0. {
        return Ok(());
    }
    let width = (f64::from(size.width) * size.density).round();
    let height = (f64::from(size.height) * size.density).round();
    if canvas.width() != width as u32 {
        canvas.set_width(width as u32)
    }
    if canvas.height() != height as u32 {
        canvas.set_height(height as u32)
    }
    let ctx = canvas
        .get_context("2d")?
        .ok_or_else(|| JsValue::from_str("Canvas 2D unavailable"))?
        .dyn_into::<Context>()?;
    let sx = width / f64::from(r.w);
    let sy = height / f64::from(r.h);
    ctx.set_transform(sx, 0., 0., sy, -sx * f64::from(r.x), -sy * f64::from(r.y))?;
    ctx.set_font(&format!("{}px sans-serif", s.font_size));
    ctx.set_line_width(1.5);
    ctx.set_text_baseline("middle");
    for chunk in s.marks.chunk_by(|a, b| a.clip == b.clip) {
        let clip = chunk[0].clip;
        ctx.save();
        ctx.begin_path();
        ctx.rect(clip.x.into(), clip.y.into(), clip.w.into(), clip.h.into());
        ctx.clip();
        let result = chunk.iter().try_for_each(|m| paint(&ctx, m));
        ctx.restore();
        result?;
    }
    Ok(())
}
fn paint(ctx: &Context, m: &Mark) -> Result<(), JsValue> {
    let ink = color(m.color);
    ctx.set_fill_style_str(&ink);
    ctx.begin_path();
    match &m.shape {
        Shape::Box(r) => ctx.fill_rect(r.x.into(), r.y.into(), r.w.into(), r.h.into()),
        Shape::Text(p, text) => ctx.fill_text(text, p.x.into(), p.y.into())?,
        Shape::Line(a, b) => {
            ctx.set_stroke_style_str(&ink);
            ctx.move_to(a.x.into(), a.y.into());
            ctx.line_to(b.x.into(), b.y.into());
            ctx.stroke();
        }
        Shape::Dot(p, r) => {
            ctx.arc(
                p.x.into(),
                p.y.into(),
                f64::from(*r),
                0.,
                std::f64::consts::TAU,
            )?;
            ctx.fill();
        }
        Shape::Polygon(poly) => {
            for p in poly {
                ctx.line_to(p.x.into(), p.y.into())
            }
            ctx.close_path();
            ctx.fill();
        }
    }
    Ok(())
}
