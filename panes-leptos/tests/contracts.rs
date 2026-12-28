use panes_leptos::*;
#[test]
fn css_layouts_are_isolated_and_positions_have_origins() {
    let layout = panes::Layout::row(["a", "b"]).unwrap();
    let css = scoped_css(&layout, 17);
    assert!(css.contains("[data-panes=\"17\"]"));
    assert!(css.contains("[data-pane=\"a\"]"));
    let frame = layout.resolve(400., 200.).unwrap();
    let b = frame.panels().find(|p| p.kind == "b").unwrap().id;
    let rect = panel_bounds(&frame, b, (21., 9.)).unwrap();
    assert_eq!((rect.x, rect.y, rect.w, rect.h), (221., 9., 200., 200.));
}
#[cfg(feature = "widgets")]
#[test]
fn keyed_cells_survive_sort_and_emit_the_full_key() {
    use panes_widgets::{Intent, Order, Row, Table, Widget};
    let mut data = Table::new(&[Row::new(u64::MAX, &["2"]), Row::new(2, &["1"])]).unwrap();
    let first = Widget::table(90, "Sizes", &["Value"], &data);
    let identity = row_keys(&first)[1];
    data.sort(0, Order::Ascending).unwrap();
    let sorted = Widget::table(90, "Sizes", &["Value"], &data);
    assert_eq!(row_keys(&sorted)[2], identity);
    let event = control_event(&sorted, identity, 0, String::new()).unwrap();
    assert_eq!(event.intent, Intent::Choose(u64::MAX));
    assert_eq!(event.key, 90);
    data.filter("nothing");
    assert!(
        control_event(
            &Widget::table(90, "Sizes", &["Value"], &data),
            identity,
            0,
            String::new()
        )
        .is_none()
    );
}

#[cfg(feature = "widgets")]
#[path = "../examples/gallery/fixtures.rs"]
pub mod fixtures;

#[cfg(feature = "widgets")]
#[test]
fn every_catalog_action_matches_the_shared_widget() {
    use panes_widgets::{Intent, Mark};
    let views = fixtures::gallery().unwrap();
    assert_eq!(views.len(), 39);
    for (ordinal, w) in views.iter().enumerate() {
        assert_eq!(w.key, ordinal as u64 + 1);
        let mut index = 0;
        for (row, parts) in row_keys(w).into_iter().zip(w.rows()) {
            for (col, part) in parts.iter().enumerate() {
                let expected = match part.mark {
                    Mark::Slider(..) => Some(Intent::Set(70)),
                    _ => w.action(index),
                };
                let event = control_event(w, row, col, "70".to_owned());
                assert_eq!(
                    event.map(|e| (e.key, e.intent)),
                    expected.map(|action| (w.key, action)),
                    "{} part {index}",
                    w.key
                );
                index += 1;
            }
        }
    }
}
