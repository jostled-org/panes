use panes::Rect;
use panes_widgets::*;

const VIEW: Rect = Rect {
    x: 20.,
    y: 30.,
    w: 200.,
    h: 140.,
};
fn button(key: Key, x: f32) -> Node<'static> {
    Node::new(
        key,
        Rect {
            x,
            w: 40.,
            h: 30.,
            ..VIEW
        },
        "Run",
        Kind::Button,
    )
}

#[test]
fn keyboard_touch_and_pointer_share_one_owner_across_relayout() {
    let mut focus = Focus::default();
    let nodes = [
        button(1, 20.),
        button(2, 70.).state(State::Disabled),
        button(3, 120.),
    ];
    assert_eq!(
        focus.route(&nodes, Input::Touch(21., 31.)).activated,
        Some(1)
    );
    let change = focus.route(&nodes, Input::Move(Direction::Right));
    assert_eq!((change.before, change.after), (Some(1), Some(3)));
    assert!(change.invalidates(1) && change.invalidates(3));
    assert_eq!(focus.route(&nodes, Input::Activate).activated, Some(3));
    assert_eq!(focus.route(&nodes, Input::Repeat).activated, None);
    assert_eq!(
        focus.route(&nodes, Input::Pointer(71., 31.)).activated,
        None
    );
    let moved = [button(3, 20.), button(1, 70.)];
    assert_eq!(focus.route(&moved, Input::Activate).activated, Some(3));
    assert_eq!(focus.route(&moved, Input::Blur).after, None);
    assert_eq!(focus.route(&moved, Input::Activate).activated, None);
}

#[test]
fn dialog_contains_focus_nested_menu_dismisses_first_then_restores() {
    let mut focus = Focus::default();
    let nodes = [
        button(1, 20.),
        button(2, 70.).inside(9),
        button(3, 120.).inside(9),
        button(4, 120.).inside(10),
    ];
    focus.route(&nodes, Input::Focus(1));
    focus.open(Overlay::dialog(9, VIEW), &nodes).unwrap();
    assert_eq!(focus.current(), Some(2));
    assert_eq!(focus.route(&nodes, Input::Previous).after, Some(3));
    assert_eq!(
        focus.route(&nodes, Input::Pointer(21., 31.)).activated,
        None
    );
    let menu = Overlay::menu(10, VIEW, (200., 160.), (80., 60.));
    assert_eq!(
        menu.bounds,
        Rect {
            x: 140.,
            y: 110.,
            w: 80.,
            h: 60.
        }
    );
    focus.open(menu, &nodes).unwrap();
    assert_eq!(focus.current(), Some(4));
    let change = focus.route(&nodes, Input::Touch(21., 31.));
    assert_eq!(
        (change.dismissed, change.after, change.activated),
        (Some(10), Some(3), None)
    );
    assert_eq!(focus.route(&nodes, Input::Escape).after, Some(1));
}

#[test]
fn drawer_allows_background_only_in_nonmodal_mode_and_restores_opener() {
    let nodes = [button(1, 20.), button(2, 150.).inside(20)];
    for modal in [false, true] {
        let drawer = Overlay::drawer(20, VIEW, 400., modal);
        assert_eq!(drawer.bounds, VIEW);
        let mut focus = Focus::default();
        focus.route(&nodes, Input::Focus(1));
        focus.open(drawer, &nodes).unwrap();
        assert_eq!(
            focus.route(&nodes, Input::Focus(1)).after == Some(1),
            !modal
        );
        assert_eq!(focus.dismiss(&nodes).after, Some(1));
    }
}

#[test]
fn button_and_icon_button_require_a_name_and_honor_availability() {
    let icon = IconButton::new(7, VIEW, "Refresh", 55).unwrap();
    assert_eq!(icon.icon, 55);
    assert_eq!(icon.button.name, "Refresh");
    assert!(IconButton::new(7, VIEW, "  ", 55).is_err());
    for state in [State::Busy, State::Disabled, State::ReadOnly] {
        let mut focus = Focus::default();
        let nodes = [button(1, 20.).state(state)];
        assert_eq!(focus.route(&nodes, Input::Touch(21., 32.)).activated, None);
        assert!(nodes[0].actions().is_empty());
    }
}

#[test]
fn label_preserves_full_text_wraps_aligns_and_truncates() {
    let label = Label::new("世界 hello", Alignment::End);
    let lines = label
        .lines(50., TextFlow::Wrap, |s| {
            Ok::<_, ()>(s.chars().count() as f32 * 10.)
        })
        .unwrap();
    assert_eq!(lines, ["世界", "hello"]);
    assert_eq!(label.anchor(VIEW), 220.);
    assert_eq!(
        label
            .lines(30., TextFlow::Truncate, |s| Ok::<_, ()>(
                s.chars().count() as f32 * 10.
            ))
            .unwrap(),
        ["世界…"]
    );
    assert_eq!(label.text, "世界 hello");
    assert_eq!(
        label
            .lines(1., TextFlow::Wrap, |s| Ok::<_, ()>(
                s.chars().count() as f32 * 20.
            ))
            .unwrap()[0],
        "世"
    );
}

#[test]
fn tooltip_keeps_focus_and_clamps_large_content() {
    let mut tip = Tooltip::default();
    tip.update(false, true);
    let bounds = tip.place(VIEW, button(1, 20.).bounds, (300., 300.));
    assert_eq!(bounds, Some(VIEW));
    tip.dismiss();
    tip.update(false, true);
    assert_eq!(tip.place(VIEW, VIEW, (10., 20.)), None);
    tip.update(false, false);
    tip.update(true, false);
    assert!(tip.place(VIEW, VIEW, (10., 20.)).is_some());
}

#[test]
fn checkbox_switch_and_accessible_values() {
    let mut check = Checkbox::Mixed;
    assert_eq!(check.value(), "mixed");
    assert_eq!(check.toggle(), Checkbox::Checked);
    assert_eq!(check.toggle(), Checkbox::Unchecked);
    let mut switch = Toggle::default();
    let mut focus = Focus::default();
    let nodes = [Node::new(1, VIEW, "Sound", Kind::Switch)];
    for event in [Input::Pointer(50., 60.), Input::Activate] {
        let change = focus.route(&nodes, event);
        assert_eq!(switch.apply(1, change), Some(switch.on()));
    }
    assert!(!switch.on());
}

#[test]
fn escape_reconciles_removed_controls_when_no_overlay_is_open() {
    let mut focus = Focus::default();
    focus.route(&[button(1, 20.)], Input::Focus(1));
    let change = focus.route(&[], Input::Escape);
    assert_eq!(change.after, None);
    assert!(change.invalidates(1));
}
