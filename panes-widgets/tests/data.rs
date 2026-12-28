use panes_widgets::*;

const ROWS: [Row; 3] = [
    Row::new(8, &["C", "12"]),
    Row::new(4, &["A", "9"]),
    Row::new(5, &["B", "22"]),
];

#[test]
fn table_maintains_keyed_selection_across_filters_updates_and_sorting() {
    let mut table = Table::new(&ROWS).unwrap();
    table.sort(0, Order::Ascending).unwrap();
    assert_eq!(table.rows()[0].key, 4);
    assert!(table.select(8));
    table.filter("b");
    assert_eq!(table.rows(), &ROWS[2..]);
    assert_eq!(table.selected(), Some(8));
    assert_eq!(table.selected_row(), Some(ROWS[0]));
    table.filter("");
    table.sort(1, Order::Descending).unwrap();
    assert_eq!(table.rows()[0].key, 5);
    table.refresh(&[ROWS[2], ROWS[1]]).unwrap();
    assert_eq!(table.selected(), None);
    assert_eq!(table.selected_row(), None);
    assert!(table.refresh(&[ROWS[0], ROWS[0]]).is_err());
    assert_eq!(table.rows().len(), 2);
    table.refresh(&[]).unwrap();
    assert!(table.rows().is_empty());
}

#[test]
fn grid_renders_a_bounded_window_and_preserves_navigation_on_update() {
    let mut rows: Vec<_> = (0..100_000)
        .map(|key| Row::new(key, &["Host", "42"]))
        .collect();
    let mut grid = Grid::new(&rows, &[120., 60.]).unwrap();
    grid.scroll(99_999, 320., 20.);
    assert_eq!(grid.window().len(), 16);
    assert_eq!(grid.window()[0].key, 99_984);
    assert!(grid.focus(99_990));
    assert_eq!(grid.navigate(Direction::Down), Some(99_991));
    assert!(grid.select(99_991));
    grid.resize_column(1, 88.).unwrap();
    assert_eq!(grid.widths(), [120., 88.]);
    assert!(grid.resize_column(0, -3.).is_err());
    rows.reverse();
    grid.refresh(&rows).unwrap();
    assert_eq!(grid.focused(), Some(99_991));
    assert_eq!(grid.selected(), Some(99_991));
    assert!(grid.window().iter().any(|r| r.key == 99_991));
    grid.scroll(0, 0., 30.);
    assert!(grid.window().is_empty());
    grid.refresh(&[]).unwrap();
    assert_eq!(grid.navigate(Direction::Down), None);
}

const TREE: [Branch; 4] = [
    Branch::new(1, None, &["Rack", "A"]),
    Branch::new(2, Some(1), &["Zulu", "10"]),
    Branch::new(3, Some(1), &["Alpha", "2"]),
    Branch::new(4, Some(2), &["Disk", "1"]),
];

#[test]
fn tree_moves_into_and_out_of_children_and_rejects_cycles() {
    let mut tree = Tree::new(&TREE).unwrap();
    assert_eq!(tree.visible().len(), 1);
    assert_eq!(tree.navigate(Direction::Right), Some(1));
    assert_eq!(tree.navigate(Direction::Right), Some(2));
    tree.navigate(Direction::Right);
    assert_eq!(tree.navigate(Direction::Down), Some(4));
    assert_eq!(tree.navigate(Direction::Left), Some(2));
    tree.toggle(1);
    assert_eq!(tree.focused(), Some(1));
    assert_eq!(
        tree.refresh(&[Branch::new(1, Some(1), &["cycle"])]),
        Err(ControlError::InvalidParent)
    );
    assert_eq!(tree.visible().len(), 1);
}

#[test]
fn tree_grid_sorts_only_siblings_and_keeps_expansion_and_selection() {
    let mut tree = Tree::new(&TREE).unwrap();
    tree.toggle(1);
    tree.toggle(2);
    tree.select(4);
    tree.sort(1, Order::Ascending).unwrap();
    tree.refresh(&[TREE[3], TREE[2], TREE[1], TREE[0]]).unwrap();
    assert_eq!(
        tree.visible()
            .iter()
            .map(|n| (n.row.key, n.depth))
            .collect::<Vec<_>>(),
        [(1, 0), (3, 1), (2, 1), (4, 2)]
    );
    assert_eq!(tree.selected(), Some(4));
    assert!(tree.expanded(2));
}

#[test]
fn log_buffer_pauses_anchored_to_key_survives_eviction_and_resumes() {
    let mut log = LogViewer::new(4).unwrap();
    for text in ["first", "match", "third", "last"] {
        log.push(text);
    }
    let key = log.search("match").next().unwrap().0;
    assert!(log.select(key));
    log.pause(1);
    log.push("next");
    assert_eq!(log.window(2).next().unwrap().0, key);
    assert_eq!(log.selected(), Some(key));
    log.push("final");
    assert_eq!(log.selected(), None);
    assert_eq!(log.window(10).count(), 4);
    log.resume();
    assert_eq!(log.window(2).last().unwrap().1, "final");
    assert!(LogViewer::new(0).is_err());
}

#[test]
fn timeline_orders_filters_and_inspects_events() {
    let mut timeline = Timeline::default();
    timeline.insert(Event {
        key: 2,
        timestamp: 20,
        category: "CPU",
        severity: Severity::Warning,
        details: "Busy",
    });
    timeline.insert(Event {
        key: 1,
        timestamp: 10,
        category: "Disk",
        severity: Severity::Info,
        details: "Ready",
    });
    assert_eq!(timeline.events(None, None).next().unwrap().key, 1);
    assert_eq!(
        timeline
            .events(Some("CPU"), Some(Severity::Warning))
            .count(),
        1
    );
    assert_eq!(timeline.inspect(2).unwrap().details, "Busy");
}

#[test]
fn pagination_keeps_a_valid_page_when_size_or_count_changes() {
    let mut pages = Pagination::new(23, 10).unwrap();
    assert!(!pages.previous());
    assert!(pages.advance());
    assert!(pages.advance());
    assert_eq!(pages.range(), 20..23);
    assert!(!pages.advance());
    pages.resize(5).unwrap();
    assert_eq!(pages.range(), 20..23);
    pages.update(3);
    assert_eq!(pages.range(), 0..3);
    pages.update(0);
    assert_eq!(pages.range(), 0..0);
    assert!(!pages.advance());
    assert!(pages.resize(0).is_err());
}

#[test]
fn filter_builder_emits_typed_removable_predicates() {
    let mut filter = FilterBuilder::default();
    filter
        .add(8, Field::Number(1), Operator::Greater, "10")
        .unwrap();
    filter
        .add(9, Field::Text(0), Operator::Contains, "B")
        .unwrap();
    assert_eq!(filter.clauses()[0].value, Value::Number(10.));
    assert_eq!(
        filter.add(10, Field::Number(1), Operator::Equal, "NaN"),
        Err(ControlError::InvalidValue)
    );
    assert_eq!(
        filter.add(10, Field::Boolean(1), Operator::Contains, "true"),
        Err(ControlError::InvalidPredicate)
    );
    assert!(!filter.matches(ROWS[0]));
    assert!(filter.matches(ROWS[2]));
    filter.remove(9);
    assert!(filter.matches(ROWS[0]));
    assert!(!filter.matches(ROWS[1]));
}

#[test]
fn refreshing_an_offscreen_cursor_preserves_the_viewport_and_column() {
    let mut grid = Grid::new(&ROWS, &[80., 40.]).unwrap();
    grid.scroll(0, 20., 20.);
    assert!(grid.focus(8));
    assert_eq!(grid.navigate(Direction::Right), Some(8));
    assert_eq!(grid.navigate(Direction::Right), Some(8));
    assert_eq!(grid.focused_cell(), Some((8, 1)));
    grid.scroll(2, 20., 20.);
    grid.refresh(&[ROWS[2], ROWS[0], ROWS[1]]).unwrap();
    assert_eq!(grid.window(), &[ROWS[2]]);
    assert_eq!(grid.navigate(Direction::Down), Some(4));
    assert_eq!(grid.focused_cell(), Some((4, 1)));
    assert_eq!(grid.window(), &[ROWS[1]]);
    assert_eq!(grid.navigate(Direction::Left), Some(4));
    assert_eq!(grid.focused_cell(), Some((4, 0)));
}
