use Direction::{Down, Left, Right, Up};
use Motion::{End, First, Home, Last, PageDown, PageUp, Step};
use panes_widgets::*;

fn nav(motion: Motion) -> Intent {
    Intent::Navigate { from: None, motion }
}
fn cell(key: Key, column: usize, motion: Motion) -> Intent {
    Intent::Navigate {
        from: Some((key, column)),
        motion,
    }
}
const ITEMS: [Item; 3] = [
    Item::new(1, "North"),
    Item {
        enabled: false,
        ..Item::new(2, "West")
    },
    Item::new(u64::MAX, "East"),
];

#[test]
fn tab_focus_wraps_skips_disabled_and_waits_for_activation() {
    let mut list = Choices::new(ChoiceMode::Tabs, &ITEMS, Some(1)).unwrap();
    for (motion, key) in [
        (Step(Right), u64::MAX),
        (Step(Right), 1),
        (Step(Left), u64::MAX),
        (Home, 1),
        (End, u64::MAX),
    ] {
        list.apply(nav(motion), "").unwrap();
        assert_eq!(list.selected(), Some(1));
        assert_eq!(
            Widget::choices(4, "Tabs", &list).active_cell(),
            Some((key, 0))
        );
    }
    list.apply(Intent::Choose(u64::MAX), "").unwrap();
    assert_eq!(list.selected(), Some(u64::MAX));
}

#[test]
fn editable_choices_open_cancel_and_commit() {
    for mode in [ChoiceMode::ComboBox, ChoiceMode::Commands] {
        let mut list = Choices::new(mode, &ITEMS, Some(1)).unwrap();
        list.apply(nav(Step(Down)), "").unwrap();
        assert!(list.is_open());
        assert_eq!(list.cursor(), Some(1));
        list.apply(nav(Step(Down)), "").unwrap();
        assert_eq!(list.cursor(), Some(u64::MAX));
        list.apply(Intent::Dismiss, "").unwrap();
        assert!(!list.is_open());
        list.apply(Intent::Edit, "ea").unwrap();
        assert_eq!(list.cursor(), Some(u64::MAX));
        list.apply(Intent::Choose(u64::MAX), "").unwrap();
        assert!(!list.is_open());
    }
}
#[test]
fn tree_navigation_exposes_key_and_depth_without_selecting() {
    let mut tree = Tree::new(&[
        Branch::new(1, None, &["A"]),
        Branch::new(2, Some(1), &["B"]),
        Branch::new(3, None, &["C"]),
    ])
    .unwrap();
    for (motion, key) in [
        (Step(Right), 1),
        (Step(Right), 2),
        (Step(Left), 1),
        (Step(Left), 1),
        (End, 3),
        (Home, 1),
    ] {
        tree.apply(nav(motion)).unwrap();
        assert_eq!(tree.focused(), Some(key));
        assert_eq!(tree.selected(), None);
    }
    assert!(!tree.expanded(1));
}
#[test]
fn tree_grid_separates_cell_steps_from_expansion() {
    let mut tree = Tree::new(&[
        Branch::new(1, None, &["A", "3"]),
        Branch::new(2, Some(1), &["B", "7"]),
    ])
    .unwrap();
    for (motion, focus) in [
        (Step(Right), (1, 0)),
        (Step(Right), (1, 1)),
        (Step(Down), (2, 1)),
        (Step(Left), (2, 0)),
        (Step(Left), (1, 0)),
        (Step(Left), (1, 0)),
    ] {
        tree.apply(nav(motion)).unwrap();
        assert_eq!(Widget::tree(5, "Grid", &tree).active_cell(), Some(focus));
    }
    assert!(!tree.expanded(1));
}
#[test]
fn grid_pages_move_by_viewport_preserve_columns_and_reject_evicted_origins() {
    let rows: Vec<_> = (1..=20).map(|key| Row::new(key, &["a", "b"])).collect();
    let mut grid = Grid::new(&rows, &[1., 1.]).unwrap();
    grid.scroll(0, 40., 10.);
    grid.apply(cell(4, 1, Step(Down))).unwrap();
    assert_eq!(grid.focused_cell(), Some((5, 1)));
    assert_eq!(grid.first_row(), 1);
    assert!(grid.apply(cell(1, 0, Step(Down))).is_err());
    for (motion, focus) in [
        (PageDown, (9, 1)),
        (Home, (9, 0)),
        (End, (9, 1)),
        (Last, (20, 1)),
        (Step(Up), (19, 1)),
        (PageUp, (15, 1)),
        (First, (1, 0)),
    ] {
        grid.apply(nav(motion)).unwrap();
        assert_eq!(grid.focused_cell(), Some(focus));
        assert_eq!(grid.selected(), None);
    }
}

#[test]
fn activation_depends_on_pattern_and_active_column() {
    let tree = Tree::new(&[
        Branch::new(1, None, &["A"]),
        Branch::new(2, Some(1), &["B"]),
    ])
    .unwrap();
    assert_eq!(
        Widget::tree(3, "Groups", &tree).activate_cursor(),
        Some(Intent::Choose(1))
    );
    let mut grid = Tree::new(&[
        Branch::new(1, None, &["A", "3"]),
        Branch::new(2, Some(1), &["B", "7"]),
    ])
    .unwrap();
    assert_eq!(
        Widget::tree(3, "Groups", &grid).activate_cursor(),
        Some(Intent::Expand(1))
    );
    grid.apply(nav(End)).unwrap();
    assert_eq!(
        Widget::tree(3, "Groups", &grid).activate_cursor(),
        Some(Intent::Choose(1))
    );
    let mut list = Choices::new(ChoiceMode::Commands, &ITEMS, None).unwrap();
    list.search("missing");
    assert_eq!(Widget::choices(10, "Search", &list).activate_cursor(), None);
    list.search("east");
    let view = Widget::choices(10, "Search", &list);
    assert_eq!(view.activate_cursor(), Some(Intent::Choose(u64::MAX)));
    assert_eq!(view.state(State::Disabled).activate_cursor(), None);
}
