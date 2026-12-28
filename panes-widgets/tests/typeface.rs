#![cfg(feature = "femtovg")]

use femtovg::{Align, Canvas, renderer::Void};
use palette_core::Color;
use panes::Rect;
use panes_widgets::{Typeface, fit_text};

const LEXEND: &[u8] = include_bytes!("fonts/lexend.ttf");
const INK: Color = Color { r: 5, g: 7, b: 9 };

#[test]
fn fitting_uses_the_rendered_weight_and_scale() -> Result<(), femtovg::ErrorKind> {
    let mut canvas = Canvas::new(Void)?;
    canvas.set_size(640, 240, 1.);
    let face = Typeface::from_bytes(&mut canvas, LEXEND, 1.5)?;
    let light = face.with_weight(300.);
    let bold = face.with_weight(800.);
    let text = "Listen today";
    let width = light.width(&canvas, text, 24.)?;
    assert!(bold.width(&canvas, text, 24.)? > width);
    let unscaled = Typeface::from_bytes(&mut canvas, LEXEND, 1.)?.with_weight(300.);
    assert_eq!(width, unscaled.width(&canvas, text, 36.)?);
    let bounds = Rect {
        x: 35.,
        y: 50.,
        w: width,
        h: 60.,
    };
    let fitted = fit_text(text, width, |s| bold.width(&canvas, s, 24.))?;
    assert!(fitted.ends_with('…'));
    for (face, expected) in [(light, text), (bold, fitted.as_ref())] {
        let drawn = face.label(&mut canvas, bounds, text, 24., Align::Right, &INK)?;
        assert_eq!(drawn, face.width(&canvas, expected, 24.)?);
        assert!(drawn <= bounds.w);
    }
    Ok(())
}

#[test]
fn tabular_labels_keep_proportional_fonts_steady() -> Result<(), femtovg::ErrorKind> {
    let mut canvas = Canvas::new(Void)?;
    canvas.set_size(640, 240, 1.);
    let normal = Typeface::from_bytes(&mut canvas, LEXEND, 1.)?.with_weight(600.);
    assert_ne!(
        normal.width(&canvas, "1", 32.)?,
        normal.width(&canvas, "8", 32.)?
    );
    let face = normal.with_tabular_digits();
    let width = face.width(&canvas, "11:11", 32.)?;
    let rect = Rect {
        x: 40.,
        y: 20.,
        w: width,
        h: 60.,
    };
    for time in ["11:11", "08:23", "45:67", "99:99"] {
        assert_eq!(width, face.width(&canvas, time, 32.)?);
        let drawn = face.label(&mut canvas, rect, time, 32., Align::Center, &INK)?;
        assert_eq!(drawn, width);
    }
    Ok(())
}
