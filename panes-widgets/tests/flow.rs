#[cfg(feature = "femtovg")]
#[path = "../examples/shared/canvas.rs"]
mod canvas;
#[path = "../examples/shared/dashboard.rs"]
pub mod dashboard;

use dashboard::Dashboard;
use panes_widgets::Input;

#[test]
fn keyboard_pointer_touch_and_resize_preserve_live_dialog_focus() {
    for mode in ["key", "pointer", "touch"] {
        let mut board = Dashboard::new().unwrap();
        board.resize(320., 480., 2.).unwrap();
        board.filter("north").unwrap();
        let row = board.nodes().iter().find(|n| n.name == "North").unwrap();
        let (pointer_x, pointer_y) = row.bounds.center();
        let input = match mode {
            "key" => {
                board.send(Input::Next).unwrap();
                Input::Activate
            }
            "pointer" => Input::Pointer(pointer_x, pointer_y),
            _ => Input::Touch(pointer_x, pointer_y),
        };
        board.send(input).unwrap();
        assert_eq!(board.active(), Some(10));
        assert_eq!(board.current(), Some(90));
        board.update().unwrap();
        assert_eq!(board.metric().as_ref(), "24 ms");
        board.resize(900., 400., 1.).unwrap();
        board.send(Input::Escape).unwrap();
        assert_eq!(board.current(), Some(10));
        assert_eq!(board.focused_label(), Some("North"));
        assert_eq!(board.active(), None);
        board.filter("missing").unwrap();
        assert_eq!(board.rows().len(), 0);
        assert_eq!(board.current(), Some(1));
    }
}

#[test]
fn live_reorder_restores_a_row_by_key() {
    let mut board = Dashboard::new().unwrap();
    board.send(Input::Next).unwrap();
    board.send(Input::Activate).unwrap();
    board.update().unwrap();
    assert_eq!(board.rows()[1].key, 10);
    board.send(Input::Activate).unwrap();
    assert_eq!(board.current(), Some(10));
}

#[cfg(feature = "femtovg")]
#[test]
fn canvas_trace_matches_the_browser_contract() {
    let mut board = Dashboard::new().unwrap();
    let mut canvas = femtovg::Canvas::new(femtovg::renderer::Void).unwrap();
    canvas.set_size(640, 240, 1.);
    let face =
        panes_widgets::Typeface::from_bytes(&mut canvas, include_bytes!("fonts/lexend.ttf"), 1.)
            .unwrap();
    board.filter("north").unwrap();
    let mut history = Vec::new();
    for event in [
        Input::Next,
        Input::Activate,
        Input::Move(panes_widgets::Direction::Down),
        Input::Activate,
        Input::Escape,
    ] {
        let activated = board.send(event).unwrap();
        canvas::draw(&mut canvas, &board, face).unwrap();
        history.push((board.current(), activated, board.focused_label().unwrap()));
    }
    assert_eq!(
        history,
        [
            (Some(10), None, "North"),
            (Some(90), Some(10), "Close details"),
            (Some(91), None, "Update readings"),
            (Some(91), Some(91), "Update readings"),
            (Some(10), None, "North")
        ]
    );
}

#[test]
fn resized_modal_routes_taps_at_the_new_bounds() {
    let mut board = Dashboard::new().unwrap();
    board.send(Input::Next).unwrap();
    board.send(Input::Activate).unwrap();
    board.resize(1200., 840., 2.).unwrap();
    let close = board.nodes().iter().find(|node| node.key == 90).unwrap();
    let (left, top) = close.bounds.center();
    assert_eq!(board.send(Input::Touch(left, top)).unwrap(), Some(90));
    assert_eq!(board.current(), Some(10));
}

#[test]
fn filtered_out_station_keeps_its_dialog_name_and_restores_to_filter() {
    let mut board = Dashboard::new().unwrap();
    board.filter("18 ms").unwrap();
    board.send(Input::Next).unwrap();
    board.send(Input::Activate).unwrap();
    board.update().unwrap();
    assert!(board.rows().is_empty());
    assert_eq!(board.label(10), Some("North"));
    assert_eq!(board.metric().as_ref(), "24 ms");
    board.send(Input::Escape).unwrap();
    assert_eq!(board.current(), Some(1));
}
