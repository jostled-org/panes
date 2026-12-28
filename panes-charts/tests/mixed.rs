#![cfg(feature = "widgets")]
#[path = "../examples/shared/gallery.rs"]
pub mod gallery;
#[path = "../examples/shared/mixed.rs"]
pub mod mixed;
use panes_charts::{Input, Inspection, Item};
use panes_widgets::{Focus, Intent};
#[test]
fn mixed_focus_filter_and_inspection_survive_resize() {
    let mut app = gallery::Dashboard::default();
    let mut focus = Focus::default();
    let before = mixed::Mixed::new(&app, 960., 190., 0).unwrap();
    let frame = before.layout.resolve(960., 190.).unwrap();
    let nodes = [
        before.filter.node(*frame.get(before.filter_id).unwrap()),
        before.scene.node(12),
        before.metric.node(*frame.get(before.metric_id).unwrap()),
    ];
    focus.route(&nodes, panes_widgets::Input::Next);
    assert_eq!(focus.current(), Some(11));
    assert_eq!(before.filter.action(0), Some(Intent::Toggle));
    app.filtered = true;
    focus.route(&nodes, panes_widgets::Input::Next);
    assert_eq!(focus.current(), Some(12));
    let mut inspect = Inspection::default();
    let t = inspect.route(&before.scene, Input::Next).unwrap();
    app.selected = Some(t.id);
    assert_eq!(app.selected, Some(Item::Sample(1, 0.)));
    let after = mixed::Mixed::new(&app, 510., 180., 0).unwrap();
    assert_eq!(after.scene.legend.len(), 1);
    assert_eq!(after.metric.parts().next().unwrap().text, t.description);
    assert_eq!(after.scene.selected().unwrap().id, t.id);
    #[cfg(all(feature = "css", feature = "wasm"))]
    for wasm in [true, false] {
        let html = after.web(510., 180., wasm).unwrap();
        assert_eq!(html.matches("data-widget=").count(), 2);
        assert_eq!(html.matches("tabindex=\"0\"").count(), 1);
    }
}
