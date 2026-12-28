#![cfg(feature = "femtovg")]

#[path = "../examples/gallery/preview.rs"]
pub mod preview;

use panes::Rect;
use panes_widgets::{Action, Role};
use preview::{Theme, render};

const FONT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fonts/lexend.ttf");

fn pixel(frame: &[u8], x: usize, y: usize) -> &[u8] {
    let start = (640 * y + x) * 4;
    &frame[start..start + 3]
}

fn check_labels(frame: &[u8], ink: &[u8]) {
    let has_ink = |x| (70..170).any(|y| pixel(frame, x, y) == ink);
    let mut clock = (0..320).filter(|&x| has_ink(x));
    let edges = clock.next().zip(clock.next_back());
    assert!(edges.is_some_and(|(left, right)| (left + right).abs_diff(320) <= 14));
    let caption = (449..600).find(|&x| has_ink(x));
    assert!(matches!(caption, Some(458..466)));
}

#[test]
fn themes_preserve_alignment_rounded_clip_and_one_focus_ring() -> Result<(), preview::Failure> {
    for theme in [Theme::Dark, Theme::Light] {
        let frame = render(FONT, "19:42", theme)?;
        let background = pixel(&frame, 0, 0);
        let surface = pixel(&frame, 360, 100);
        let ink = pixel(&frame, 341, 120);
        assert_ne!(ink, background);
        assert_ne!(surface, background);
        assert_ne!(surface, ink);
        check_labels(&frame, ink);

        // The image starts at (369, 85). Its rounded corner reveals the surface.
        assert_eq!(pixel(&frame, 370, 86), surface);
        assert_ne!(pixel(&frame, 380, 97), surface);
        assert_ne!(pixel(&frame, 380, 97), pixel(&frame, 428, 144));
        assert_eq!(pixel(&frame, 440, 120), surface);

        // A vertical cut through the button crosses the accent exactly twice.
        let hits: Vec<_> = (0..240).filter(|&y| pixel(&frame, 450, y) == ink).collect();
        assert_eq!(hits, (32..37).chain(203..208).collect::<Vec<_>>());
        assert_eq!(pixel(&frame, 450, 40), background);
        assert_eq!(pixel(&frame, 450, 200), background);
    }
    Ok(())
}

#[test]
fn canvas_and_host_agree_on_action_semantics() -> Result<(), preview::Failure> {
    let layout = panes::Layout::row(["clock", "button"])?;
    let resolved = layout.resolve(640., 240.)?;
    let panel: Rect = *resolved.panels().find(|p| p.kind == "button").unwrap().rect;
    let host = Action::new(preview::button_bounds(panel), "Listen", 0);
    let mut canvas = femtovg::Canvas::new(femtovg::renderer::Void)?;
    let drawn = preview::draw(&mut canvas, FONT, "19:42", Theme::Dark)?;
    assert_eq!((drawn.role(), drawn.label), (Role::Button, host.label));
    assert_eq!(drawn.bounds, host.bounds);
    for selection in [None, Some(0), Some(1)] {
        assert_eq!(drawn.focused(selection), host.focused(selection));
        assert_eq!(drawn.activate(selection), host.activate(selection));
    }
    Ok(())
}

#[path = "../examples/shared/canvas.rs"]
pub mod canvas;
#[path = "../examples/shared/dashboard.rs"]
pub mod dashboard;

#[test]
fn dashboard_separates_modal_from_rows_and_draws_a_station_heading() -> Result<(), preview::Failure>
{
    let mut board = dashboard::Dashboard::new().unwrap();
    board.filter("north").unwrap();
    board.send(panes_widgets::Input::Next).unwrap();
    board.send(panes_widgets::Input::Activate).unwrap();
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        let face = panes_widgets::Typeface::load(canvas, FONT, 1.)?;
        canvas::draw(canvas, &board, face)?;
        Ok(())
    })?;
    let button = pixel(&frame, 440, 130);
    let row = pixel(&frame, 70, 90);
    assert!(row[2] < button[2]);
    assert_ne!(pixel(&frame, 145, 100), button);
    assert!((37..48).any(|y| (180..460).any(|x| pixel(&frame, x, y)[0] > 120)));
    Ok(())
}
