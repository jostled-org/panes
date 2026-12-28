use panes::Rect;
use panes_widgets::*;

const ITEMS: [Item; 4] = [
    Item::new(1, "Overview"),
    Item {
        enabled: false,
        ..Item::new(2, "Offline")
    },
    Item::new(3, "Devices"),
    Item::new(4, "Settings"),
];

#[test]
fn dropdown_skips_disabled_and_rolls_back() {
    let mut list = Choices::new(ChoiceMode::Select, &ITEMS, Some(1)).unwrap();
    list.open();
    assert_eq!(list.step(Direction::Down), Some(3));
    list.cancel();
    assert_eq!(list.selected(), Some(1));
    assert!(!list.is_open());
    assert_eq!(list.choose(2), None);
}

#[test]
fn search_handles_empty_results_cancellation_and_committed_keys() {
    let mut list = Choices::new(ChoiceMode::ComboBox, &ITEMS, Some(3)).unwrap();
    list.search("missing");
    assert_eq!(list.matches().count(), 0);
    assert_eq!(list.commit(), None);
    list.cancel();
    assert_eq!(list.display(), "Devices");
    list.search("SET");
    assert_eq!(list.commit(), Some(4));
    assert_eq!(list.display(), "Settings");
}

#[test]
fn palette_emits_action_once_without_retaining_a_selection() {
    let mut list = Choices::new(ChoiceMode::Commands, &ITEMS, None).unwrap();
    list.search("ev");
    assert_eq!(list.commit(), Some(3));
    assert_eq!(list.commit(), None);
    assert_eq!(list.selected(), None);
}

#[test]
fn radio_group_moves_single_selection_but_tabs_wait_for_commit() {
    let mut radio = Choices::new(ChoiceMode::Radio, &ITEMS, Some(1)).unwrap();
    radio.step(Direction::Right);
    assert_eq!(radio.selected(), Some(3));
    let mut tabs = Choices::new(ChoiceMode::Tabs, &ITEMS, Some(1)).unwrap();
    tabs.step(Direction::Left);
    assert_eq!(tabs.cursor(), Some(4));
    assert_eq!(tabs.selected(), Some(1));
    tabs.refresh(&[ITEMS[3], ITEMS[0]]).unwrap();
    assert_eq!(tabs.commit(), Some(4));
}

#[test]
fn sidebar_and_breadcrumbs_keep_hidden_names_and_ancestors_reachable() {
    let mut nav = Choices::new(ChoiceMode::Sidebar, &ITEMS, Some(3)).unwrap();
    assert!(nav.collapsed(70., 1.5));
    let node = nav.node(3, Rect::default()).unwrap();
    assert!(node.selected);
    assert_eq!(node.name, "Devices");
    assert_eq!(nav.choose(1), Some(1));
    let crumbs = Breadcrumbs::new(&ITEMS).unwrap();
    assert_eq!(crumbs.current().unwrap().key, 4);
    let (hidden, shown) = crumbs.layout(90., |s| s.len() as f32 * 10.);
    assert_eq!(shown, [ITEMS[3]]);
    assert_eq!(hidden, &ITEMS[..3]);
    assert_eq!(crumbs.ancestor(1), Some(1));
    assert_eq!(crumbs.ancestor(4), None);
}

#[test]
fn multi_select_and_accordion_use_unique_stable_keys() {
    let mut set = MultiSelect::default();
    assert!(set.add(3));
    assert!(!set.add(3));
    set.add(1);
    assert_eq!(set.keys().collect::<Vec<_>>(), [1, 3]);
    assert!(set.remove(1));
    set.clear();
    assert_eq!(set.keys().count(), 0);
    for multiple in [false, true] {
        let mut accordion = Accordion::new(multiple);
        accordion.toggle(1);
        accordion.toggle(3);
        assert_eq!(accordion.expanded(1), multiple);
        assert!(accordion.expanded(3));
        accordion.toggle(3);
        assert!(!accordion.expanded(3));
    }
}

#[test]
fn context_menu_skips_unavailable_items_and_restores_keyboard_opener() {
    let viewport = Rect {
        x: 0.,
        y: 0.,
        w: 240.,
        h: 150.,
    };
    let opener = Node::new(7, viewport, "File", Kind::Button);
    for point in [None, Some((220., 145.))] {
        let mut focus = Focus::default();
        focus.route(&[opener], Input::Focus(7));
        let mut menu = ContextMenu::open(9, viewport, opener, point, &ITEMS, &mut focus).unwrap();
        assert_eq!(focus.current(), Some(1));
        assert_eq!(
            menu.route(&mut focus, Input::Next, &[opener]).activated,
            None
        );
        assert_eq!(focus.current(), Some(3));
        let change = menu.route(&mut focus, Input::Activate, &[opener]);
        assert_eq!(change.activated, Some(3));
        assert_eq!(change.after, Some(7));
    }
}

#[test]
fn failing_to_open_a_menu_keeps_focus_and_the_overlay_stack() {
    let mut focus = Focus::default();
    let anchor = Node::new(7, Rect::default(), "File", Kind::Button);
    let first = Node::new(8, Rect::default(), "Edit", Kind::Button);
    focus.route(&[first, anchor], Input::Focus(8));
    assert!(matches!(
        ContextMenu::open(9, Rect::default(), anchor, None, &[], &mut focus),
        Err(ControlError::NoFocusTarget)
    ));
    assert_eq!(focus.current(), Some(8));
    assert_eq!(focus.top(), None);
}
