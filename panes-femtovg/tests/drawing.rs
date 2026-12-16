#[path = "support/offscreen.rs"]
mod offscreen;
#[path = "../examples/panels/scene.rs"]
mod scene;

use std::rc::Rc;

use femtovg::{Canvas, Color, FillRule, Paint, Path, renderer::WGPURenderer};
use offscreen::{Offscreen, RenderError, WIDTH};
use panes::Rect;
use panes_femtovg::{Clip, with_clip};

const RED: [u8; 3] = [255, 0, 0];

fn fill(canvas: &mut Canvas<WGPURenderer>, rect: [f32; 4], [r, g, b]: [u8; 3]) {
    let [x, y, width, height] = rect;
    let mut path = Path::new();
    path.rect(x, y, width, height);
    canvas.fill_path(&path, &Paint::color(Color::rgb(r, g, b)));
}

fn check_pixel(pixels: &[u8], x: u32, y: u32, [r, g, b]: [u8; 3]) {
    let start = ((y * WIDTH + x) * 4) as usize;
    assert_eq!(
        &pixels[start..start + 4],
        &[r, g, b, 255],
        "pixel ({x}, {y})"
    );
}

#[test]
fn offscreen_reads_canvas_pixels() {
    let mut target = Offscreen::new().unwrap();
    fill(&mut target.canvas, [0.0, 0.0, 32.0, 32.0], RED);
    let pixels = target.read().unwrap();
    check_pixel(&pixels, 8, 8, RED);
    check_pixel(&pixels, 40, 80, [0; 3]);
}

#[test]
fn offscreen_reuses_device_across_threads_with_fresh_canvas_state() {
    let mut first = Offscreen::new().unwrap();
    let device = first.device().clone();
    first.canvas.translate(12.0, 16.0);
    fill(&mut first.canvas, [0.0, 0.0, 32.0, 32.0], RED);
    check_pixel(&first.read().unwrap(), 20, 24, RED);

    std::thread::spawn(move || {
        let mut next = Offscreen::new().unwrap();
        assert_eq!(next.device(), &device);
        fill(&mut next.canvas, [0.0, 0.0, 8.0, 8.0], GREEN);
        let pixels = next.read().unwrap();
        check_pixel(&pixels, 4, 4, GREEN);
        check_pixel(&pixels, 20, 24, BLACK);
    })
    .join()
    .unwrap();
}

const PANEL: Rect = Rect {
    x: 8.0,
    y: 20.0,
    w: 48.0,
    h: 48.0,
};
const SIBLING: Rect = Rect { x: 72.0, ..PANEL };
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const BLACK: [u8; 3] = [0; 3];
const OVERFLOW: [f32; 4] = [-12.0, -12.0, 72.0, 72.0];

fn parent() -> Result<Offscreen, RenderError> {
    let mut target = Offscreen::new()?;
    target.canvas.translate(4.0, 6.0);
    target.canvas.scissor(16.0, 8.0, 96.0, 80.0);
    Ok(target)
}

fn probe(pixels: &[u8], x: u32, y: u32, color: [u8; 3]) {
    check_pixel(pixels, x + 4, y + 6, color);
}

fn draw_panel(clip: Clip) -> Result<Box<[u8]>, RenderError> {
    let mut target = parent()?;
    with_clip(&mut target.canvas, &PANEL, clip, |canvas| {
        assert_eq!(canvas.transform().transform_point(0.0, 0.0), (12.0, 26.0));
        fill(canvas, OVERFLOW, RED);
        fill(canvas, [12.0, 8.0, 6.0, 6.0], BLUE);
        Ok::<_, RenderError>(())
    })?;
    target.read()
}

#[test]
fn rect_clip_uses_local_origin_and_parent_intersection() {
    let pixels = draw_panel(Clip::Rect).unwrap();
    probe(&pixels, 22, 30, BLUE);
    probe(&pixels, 32, 40, RED);
    probe(&pixels, 12, 40, BLACK);
    probe(&pixels, 60, 40, BLACK);
    probe(&pixels, 32, 16, BLACK);
    probe(&pixels, 32, 72, BLACK);
}

#[test]
fn scaled_parent_path_survives_child_clip() -> Result<(), RenderError> {
    let mut target = Offscreen::new()?;
    let canvas = &mut target.canvas;
    canvas.translate(4.0, 6.0);
    canvas.scale(2.0, 1.0);
    let mut parent = Path::new();
    parent.rect(16.0, 8.0, 32.0, 76.0);
    canvas.clip_path(&parent, FillRule::NonZero);
    let original = canvas.transform();
    with_clip(canvas, &PANEL, Clip::Rect, |local| {
        assert_eq!(local.transform().transform_point(0.0, 0.0), (20.0, 26.0));
        fill(local, OVERFLOW, RED);
        Ok::<_, RenderError>(())
    })?;
    assert_eq!(canvas.transform(), original);
    fill(canvas, [0.0, 72.0, 64.0, 8.0], BLUE);
    let pixels = target.read()?;
    // The parent spans device x = 36..100, including after the child returns.
    check_pixel(&pixels, 28, 46, BLACK);
    check_pixel(&pixels, 64, 46, RED);
    check_pixel(&pixels, 64, 82, BLUE);
    check_pixel(&pixels, 108, 82, BLACK);
    Ok(())
}

fn check_restoration(clip: Clip, result: Result<Rc<()>, Rc<()>>) -> Result<(), RenderError> {
    let mut target = parent()?;
    let original = target.canvas.transform();
    let expected = result.clone();
    let mut calls = 0;
    let actual = with_clip(&mut target.canvas, &PANEL, clip, |canvas| {
        calls += 1;
        fill(canvas, OVERFLOW, RED);
        canvas.translate(20.0, 12.0);
        canvas.intersect_scissor(0.0, 0.0, 2.0, 2.0);
        result
    });
    assert_eq!(calls, 1);
    assert_eq!(target.canvas.transform(), original);
    assert!(matches!((actual, expected),
        (Ok(a), Ok(b)) | (Err(a), Err(b)) if Rc::ptr_eq(&a, &b)
    ));
    check_sibling(target)
}

fn check_sibling(mut target: Offscreen) -> Result<(), RenderError> {
    with_clip(&mut target.canvas, &SIBLING, Clip::Rect, |canvas| {
        fill(canvas, OVERFLOW, GREEN);
        Ok::<_, RenderError>(())
    })?;
    fill(&mut target.canvas, [62.0, 74.0, 5.0, 5.0], BLUE);
    let pixels = target.read()?;
    probe(&pixels, 32, 40, RED);
    probe(&pixels, 88, 40, GREEN);
    probe(&pixels, 116, 40, BLACK);
    probe(&pixels, 64, 76, BLUE);
    Ok(())
}

#[test]
fn success_restores_state_before_sibling() -> Result<(), RenderError> {
    check_restoration(Clip::Rect, Ok(Rc::new(())))
}

#[test]
fn error_restores_state_before_sibling() -> Result<(), RenderError> {
    check_restoration(Clip::Rect, Err(Rc::new(())))
}

#[test]
fn partial_parent_preserves_rounded_corner() -> Result<(), RenderError> {
    let rectangular = draw_panel(Clip::Rect)?;
    let rounded = draw_panel(Clip::Rounded { radius: 16.0 })?;
    probe(&rectangular, 53, 22, RED);
    probe(&rounded, 53, 22, BLACK);
    probe(&rounded, 48, 36, RED);
    probe(&rounded, 12, 40, BLACK);
    Ok(())
}

#[test]
fn rounded_clip_restores_state_on_both_results() -> Result<(), RenderError> {
    let clip = Clip::Rounded { radius: 16.0 };
    check_restoration(clip, Ok(Rc::new(())))?;
    check_restoration(clip, Err(Rc::new(())))
}

#[test]
fn rounded_radius_respects_panel_bounds() -> Result<(), RenderError> {
    let rectangular = draw_panel(Clip::Rect)?;
    probe(&rectangular, 32, 44, RED);
    for radius in [0.0, -8.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let pixels = draw_panel(Clip::Rounded { radius })?;
        assert!(
            pixels == rectangular,
            "radius {radius} must give a rectangle"
        );
    }
    let circle = draw_panel(Clip::Rounded { radius: 24.0 })?;
    probe(&circle, 32, 44, RED);
    probe(&circle, 53, 22, BLACK);
    assert!(circle == draw_panel(Clip::Rounded { radius: 100.0 })?);
    Ok(())
}

#[test]
fn example_draws_overlay_above_both_panels() {
    let mut target = Offscreen::new().unwrap();
    scene::draw(&mut target.canvas).unwrap();
    let pixels = target.read().unwrap();
    check_pixel(&pixels, 16, 48, [24, 46, 78]);
    check_pixel(&pixels, 112, 48, [24, 126, 132]);
    check_pixel(&pixels, 56, 48, [255, 192, 72]);
    check_pixel(&pixels, 72, 48, [255, 192, 72]);
}
