use panes_widgets::*;

const SMALL: &str = "9007199254740992";
const BIG: &str = "9007199254740993";
const ROWS: [Row; 2] = [Row::new(2, &[BIG]), Row::new(1, &[SMALL])];
#[test]
fn keyboard_never_activates_a_replacement_row() {
    let mut grid = Grid::new(&ROWS, &[80.]).unwrap();
    grid.scroll(0, 20., 20.);
    assert!(grid.focus(2));
    grid.scroll(1, 20., 20.);
    let area = panes::Rect {
        x: 0.,
        y: 0.,
        w: 80.,
        h: 20.,
    };
    let view = Widget::grid(34, "Disks", &grid).focused(true);
    assert_eq!(view.input(area, Input::Activate), None);
    assert_eq!(view.cursor(), None);
    assert_eq!(
        view.input(area, Input::Pointer(10., 10.)),
        Some(Intent::Choose(1))
    );
    grid.scroll(0, 20., 20.);
    assert_eq!(
        Widget::grid(34, "Disks", &grid)
            .focused(true)
            .input(area, Input::Activate),
        Some(Intent::Choose(2))
    );
}
#[test]
fn capacity_sort_is_exact_and_transitive() {
    let mut table = Table::new(&[
        ROWS[0],
        Row::new(3, &["9007199254740992.5"]),
        ROWS[1],
        Row::new(4, &["-9007199254740992"]),
        Row::new(5, &["-9007199254740993"]),
    ])
    .unwrap();
    table.sort(0, Order::Ascending).unwrap();
    assert_eq!(
        table.rows().iter().map(|r| r.key).collect::<Vec<_>>(),
        [5, 4, 1, 3, 2]
    );
    let mut tree =
        Tree::new(&[Branch::new(2, None, &[BIG]), Branch::new(1, None, &[SMALL])]).unwrap();
    tree.sort(0, Order::Ascending).unwrap();
    assert_eq!(tree.visible()[0].row.key, 1);
}
#[test]
fn capacity_filter_keeps_typed_value_and_distinguishes_bytes() {
    for (op, raw, expected) in [
        (Operator::Equal, BIG, [true, false]),
        (Operator::Greater, SMALL, [true, false]),
        (Operator::Less, BIG, [false, true]),
        (Operator::Equal, "9.007199254740993e15", [true, false]),
    ] {
        let mut f = FilterBuilder::default();
        f.add(1, Field::Number(0), op, raw).unwrap();
        assert_eq!(ROWS.map(|r| f.matches(r)), expected);
        let clauses = f.into_filter();
        assert_eq!(ROWS.map(|r| clauses[0].matches(r)), expected);
    }
}
#[cfg(any(feature = "css", feature = "wasm"))]
#[test]
fn each_disclosure_names_the_branch() {
    let mut tree = Tree::new(&[
        Branch::new(1, None, &["A & B"]),
        Branch::new(2, Some(1), &["Zero"]),
        Branch::new(3, None, &["West"]),
        Branch::new(4, Some(3), &["One"]),
    ])
    .unwrap();
    tree.toggle(1);
    let html = Widget::tree(17, "Storage", &tree).html();
    assert!(html.contains("aria-label=\"Collapse A &amp; B\""));
    assert!(html.contains("aria-label=\"Expand West\""));
    assert!(html.contains("role=\"treegrid\"") && html.contains("aria-level=\"2\""));
}
#[test]
fn headings_only_offer_valid_sorts() {
    let mut table = Table::new(&[]).unwrap();
    let headers = ["Bytes", "Absent"];
    let snapshot = Widget::table(16, "Size", &headers, &table);
    assert_eq!(snapshot.action(0), None);
    table.refresh(&ROWS).unwrap();
    table.filter("nothing");
    let view = Widget::table(16, "Size", &headers, &table);
    assert_eq!(view.action(0), Some(Intent::Sort(0)));
    assert_eq!(view.action(1), None);
    table.sort(0, Order::Ascending).unwrap();
}

#[test]
fn grid_toolbar_scrolls_and_resizes_without_retargeting() {
    let mut grid = Grid::new(&ROWS, &[60., 70.]).unwrap();
    grid.scroll(0, 24., 24.);
    grid.focus(2);
    let controls = Widget::grid_controls(80, "Sizes", &grid);
    assert_eq!(controls.action(0), None);
    grid.apply(controls.action(1).unwrap()).unwrap();
    assert_eq!(grid.first_row(), 1);
    assert_eq!(grid.focused(), Some(2));
    grid.apply(controls.action(3).unwrap()).unwrap();
    assert!(grid.widths()[0] > 60.);
}
#[test]
fn date_controls_enforce_bounds() {
    use time::{Duration, OffsetDateTime};
    let start = OffsetDateTime::UNIX_EPOCH;
    let mut date = DateTimePicker::new(start, start + Duration::DAY, start).unwrap();
    let view = Widget::date_time(26, "Start", &date).unwrap();
    assert_eq!(view.action(1), None);
    date.apply(view.action(2).unwrap(), "").unwrap();
    assert_eq!(date.value(), start + Duration::DAY);
    assert_eq!(
        Widget::date_time(26, "Start", &date).unwrap().action(2),
        None
    );
}
#[test]
fn predicate_editor_validates_and_commits_exact_drafts() {
    let mut filter = FilterBuilder::default();
    let mut editor =
        FilterEditor::new(&[("Name", Field::Text(0)), ("Size", Field::Number(0))]).unwrap();
    editor.apply(Intent::Add, "", &mut filter).unwrap();
    editor.apply(Intent::NextField, "", &mut filter).unwrap();
    editor.apply(Intent::Edit, "bad", &mut filter).unwrap();
    assert!(editor.apply(Intent::Commit, "", &mut filter).is_err());
    assert!(filter.clauses().is_empty());
    editor.apply(Intent::Edit, BIG, &mut filter).unwrap();
    editor.apply(Intent::Commit, "", &mut filter).unwrap();
    assert_eq!(ROWS.map(|r| filter.matches(r)), [true, false]);
}
