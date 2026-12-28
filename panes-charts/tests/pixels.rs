#![cfg(all(
    feature = "widgets",
    feature = "femtovg",
    any(feature = "css", feature = "wasm")
))]
#[path = "../examples/shared/preview.rs"]
pub mod preview;
use panes::Rect;
use panes_charts::*;

#[test]
fn browser_and_native_share_geometry_and_leave_neighbors_untouched() {
    let samples = [Sample::new(0., -1.), Sample::new(1., 3.)];
    let series = [Series::new(12, "Values", &samples)];
    for theme in [Theme::dark(), Theme::light()] {
        for scale in [1., 2.] {
            let mut chart = Chart::new("Bar", Kind::Bar(Orientation::Vertical), &series);
            chart.selected = Some(Item::Sample(12, 1.));
            chart.theme = theme;
            let bounds = Rect {
                x: 19.,
                y: 21.,
                w: 260.,
                h: 94.,
            };
            let scene = chart.resolve(bounds, &DefaultLabels).unwrap();
            let frame = preview::render_with(|canvas| {
                canvas.set_size(640, 240, 1.);
                canvas.clear_rect(0, 0, 640, 240, femtovg::Color::rgb(250, 5, 245));
                canvas.scale(scale, scale);
                let font = canvas.add_font_mem(include_bytes!("../examples/shared/lexend.ttf"))?;
                scene.draw(canvas, font)?;
                Ok(())
            })
            .unwrap();
            let rgb = |x: f32, y: f32| {
                let i = ((y * scale) as usize * 640 + (x * scale) as usize) * 4;
                &frame[i..i + 3]
            };
            assert_eq!(rgb(17., 25.), [250, 5, 245]);
            assert_eq!(rgb(282., 27.), [250, 5, 245]);
            let selected = scene.selected().unwrap();
            let p = selected.anchor;
            assert_eq!(scene.hit(p).unwrap().value, Value::Known(3.));
            let bar = match selected.zone {
                Zone::Box(r) => r,
                _ => panic!("expected a rectangular hit zone"),
            };
            let svg = scene.svg();
            assert!(svg.contains(&format!(
                "x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"",
                bar.x, bar.y, bar.w, bar.h
            )));
            assert!(svg.contains("Selected Values · 1 · 3"));
            assert_eq!(rgb(p.x + 10., p.y), theme.color(12));
        }
    }
}
