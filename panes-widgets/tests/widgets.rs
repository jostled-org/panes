use panes::Rect;
use panes_widgets::*;
const AREA: Rect = Rect {
    x: 10.,
    y: 12.,
    w: 200.,
    h: 48.,
};

#[test]
fn controls_share_accessible_state_and_input_without_a_renderer() {
    let check = Widget::checkbox(7, "Alerts", Checkbox::Mixed);
    assert_eq!(check.node(AREA).value(), Some("mixed"));
    assert_eq!(
        check.input(AREA, Input::Touch(20., 25.)),
        Some(Intent::Toggle)
    );
    assert_eq!(check.input(AREA, Input::Pointer(0., 0.)), None);
    assert_eq!(
        check.focused(true).input(AREA, Input::Activate),
        Some(Intent::Toggle)
    );
    let slider = Slider::new(Scale::new(10, 30, 5).unwrap(), 15).unwrap();
    let view = Widget::slider(8, "Volume", &slider).focused(true);
    assert_eq!(
        view.input(AREA, Input::Move(Direction::Right)),
        Some(Intent::Set(20))
    );
    assert_eq!(
        view.input(AREA, Input::Touch(160., 30.)),
        Some(Intent::Set(25))
    );
    assert_eq!(
        view.state(State::Disabled).input(AREA, Input::Activate),
        None
    );
}
#[test]
fn tree_hit_targets_follow_expansion_and_stable_row_keys() {
    let mut tree = Tree::new(&[
        Branch::new(10, None, &["US"]),
        Branch::new(3, Some(10), &["East"]),
    ])
    .unwrap();
    let view = Widget::tree(1, "Servers", &tree);
    assert_eq!(
        view.input(AREA, Input::Pointer(12., 13.)),
        Some(Intent::Expand(10))
    );
    tree.toggle(10);
    let view = Widget::tree(1, "Servers", &tree);
    assert_eq!(
        view.input(AREA, Input::Pointer(110., 50.)),
        Some(Intent::Choose(3))
    );
}

#[test]
fn composite_controls_can_receive_focus_and_activate_their_selected_item() {
    let options = [Item::new(4, "Four"), Item::new(5, "Five")];
    let mut choices = Choices::new(ChoiceMode::Tabs, &options, Some(4)).unwrap();
    choices.step(Direction::Right);
    let view = Widget::choices(12, "Views", &choices).focused(true);
    let mut focus = Focus::default();
    assert_eq!(focus.route(&[view.node(AREA)], Input::Next).after, Some(12));
    assert_eq!(view.input(AREA, Input::Activate), Some(Intent::Choose(5)));
}
#[test]
fn picker_presentation_round_trips_with_an_explicit_offset() {
    use time::{Duration, OffsetDateTime};
    let start = OffsetDateTime::UNIX_EPOCH;
    let mut picker = DateTimePicker::new(start, start + Duration::days(3), start).unwrap();
    picker.type_value("1970-01-01T12:00:00.125+05:30").unwrap();
    let prior = picker.value();
    let view = Widget::date_time(9, "Start", &picker).unwrap();
    picker.type_value(view.node(AREA).value().unwrap()).unwrap();
    assert_eq!(picker.value(), prior);
    assert_eq!(picker.value().offset(), prior.offset());
}

#[cfg(feature = "femtovg")]
#[test]
fn canvas_drag_maps_to_drawn_track_before_numeric_label() {
    let slider = Slider::new(Scale::new(0, 100, 1).unwrap(), 10).unwrap();
    let view = Widget::slider(3, "Volume", &slider);
    assert_eq!(
        view.canvas_input(AREA, Input::Touch(77.35, 34.)),
        Some(Intent::Set(50))
    );
    assert_eq!(
        view.canvas_input(AREA, Input::Pointer(145., 34.)),
        Some(Intent::Set(100))
    );
    assert_eq!(
        view.canvas_input(AREA, Input::Pointer(10., 34.)),
        Some(Intent::Set(0))
    );
}
#[cfg(feature = "ratatui")]
#[test]
fn terminal_clicks_use_rounded_cell_edges_at_a_nonzero_origin() {
    let options = [Item::new(4, "Four"), Item::new(5, "Five")];
    let tabs = Choices::new(ChoiceMode::Tabs, &options, Some(4)).unwrap();
    let view = Widget::choices(9, "Views", &tabs);
    let area = ratatui::layout::Rect::new(10, 5, 11, 3);
    assert_eq!(
        view.terminal_input(area, Input::Pointer(15., 5.)),
        Some(Intent::Choose(4))
    );
    assert_eq!(
        view.terminal_input(area, Input::Pointer(16., 5.)),
        Some(Intent::Choose(5))
    );
    assert_eq!(view.terminal_input(area, Input::Pointer(21., 5.)), None);
}
#[cfg(any(feature = "css", feature = "wasm"))]
#[test]
fn browser_range_events_reject_invalid_or_disabled_values() {
    let slider = Slider::new(Scale::new(0, 100, 5).unwrap(), 10).unwrap();
    let view = Widget::slider(3, "Volume", &slider);
    assert_eq!(view.web_action(0, "20"), Ok(Some(Intent::Set(20))));
    assert_eq!(view.web_action(0, "26"), Err(ControlError::OffStep));
    assert_eq!(view.state(State::Disabled).web_action(0, "25"), Ok(None));
}

#[test]
fn directional_navigation_skips_disabled_parts_and_can_reach_disclosure_buttons() {
    let mut items = [
        Item::new(1, "North"),
        Item::new(2, "East"),
        Item::new(3, "West"),
    ];
    items[1].enabled = false;
    let choices = Choices::new(ChoiceMode::Tabs, &items, Some(1)).unwrap();
    let mut tabs = Widget::choices(9, "Station", &choices).focused(true);
    assert!(tabs.navigate(AREA, Direction::Right));
    assert_eq!(tabs.input(AREA, Input::Activate), Some(Intent::Choose(3)));
    let tree = Tree::new(&[
        Branch::new(5, None, &["Root"]),
        Branch::new(6, Some(5), &["Leaf"]),
    ])
    .unwrap();
    let mut view = Widget::tree(4, "Tree", &tree).focused(true);
    assert!(view.navigate(AREA, Direction::Left));
    assert_eq!(view.input(AREA, Input::Activate), Some(Intent::Expand(5)));
}
