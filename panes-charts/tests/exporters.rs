#![cfg(any(
    feature = "css",
    feature = "wasm",
    feature = "egui",
    feature = "ratatui",
    feature = "femtovg"
))]
#[cfg(feature = "egui")]
#[path = "../examples/shared/context.rs"]
mod context;
#[path = "../examples/shared/gallery.rs"]
pub mod gallery;
use panes::Rect;
use panes_charts::*;
fn scenes() -> Result<Vec<Scene>, ChartError> {
    let mut output = Vec::new();
    for scale in [1., 2.] {
        for theme in [Theme::light(), Theme::dark()] {
            let view = gallery::Dashboard {
                light: theme == Theme::light(),
                ..Default::default()
            };
            let r = Rect {
                x: 29.,
                y: 16.,
                w: 380. * scale,
                h: 180. * scale,
            };
            let scenes = view.gallery(r)?;
            assert_eq!(scenes.len(), 10);
            for scene in scenes {
                assert!(!scene.targets.is_empty(), "{}", scene.title);
                assert!(scene.marks.iter().all(Mark::finite));
                let mut state = Inspection::default();
                let target = state
                    .route(&scene, Input::Next)
                    .ok_or(ChartError::Geometry)?;
                assert_eq!(
                    state
                        .route(&scene, Input::Activate)
                        .ok_or(ChartError::Geometry)?
                        .id,
                    target.id
                );
                output.push(scene);
            }
        }
    }
    Ok(output)
}
#[test]
#[cfg(any(feature = "css", feature = "wasm"))]
fn browser_geometry_text_and_accessibility() {
    for scene in scenes().unwrap() {
        let html = scene.svg();
        assert!(html.contains("viewBox=\"29 16 "));
        assert!(html.contains(scene.title.as_ref()));
        assert!(html.contains("<desc>"));
        assert!(html.contains("tabindex=\"0\""));
        assert!(!html.contains("NaN"));
    }
    let scene = Chart::new("<script>&", Kind::Line, &[])
        .resolve(
            Rect {
                x: 0.,
                y: 0.,
                w: 220.,
                h: 100.,
            },
            &DefaultLabels,
        )
        .unwrap();
    assert!(!scene.svg().contains("<script>"));
}
#[test]
#[cfg(feature = "femtovg")]
fn canvas_uses_same_scene() {
    let mut canvas = femtovg::Canvas::new(femtovg::renderer::Void).unwrap();
    canvas.set_size(820, 480, 1.);
    let font = canvas
        .add_font_mem(include_bytes!("../examples/shared/lexend.ttf"))
        .unwrap();
    for scene in scenes().unwrap() {
        scene.draw(&mut canvas, font).unwrap();
        canvas.flush_to_output(());
    }
}
#[test]
#[cfg(feature = "egui")]
fn egui_emits_clipped_shapes() {
    let ctx = context::context();
    for scene in scenes().unwrap() {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| scene.paint(ui.painter()));
        assert!(out.shapes.len() >= scene.marks.len());
        out.textures_delta.clear();
    }
}
#[test]
#[cfg(feature = "ratatui")]
fn terminal_keeps_neighbors_and_inspects_cells() {
    use ratatui::{buffer::Buffer, layout::Rect};
    for scene in scenes().unwrap() {
        let mut buf = Buffer::empty(Rect::new(0, 0, 60, 24));
        let area = Rect::new(4, 3, 42, 15);
        scene.terminal(area, &mut buf);
        assert!(buf.content.iter().any(|c| c.symbol() != " "));
        assert_eq!(buf[(46, 5)].symbol(), " ");
        assert_eq!(buf[(3, 9)].symbol(), " ");
        let p = scene.targets[0].anchor;
        let x = 4 + ((p.x - scene.bounds.x) / scene.bounds.w * 42.) as u16;
        let y = 3 + ((p.y - scene.bounds.y) / scene.bounds.h * 15.) as u16;
        assert!(scene.terminal_hit(area, x.min(45), y.min(17)).is_some());
        assert!(scene.terminal_hit(area, 46, 6).is_none());
    }
}
