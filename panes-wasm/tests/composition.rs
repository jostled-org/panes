#[test]
fn resolved_content_uses_panel_coordinates() {
    let layout = panes::Layout::row(["control", "plot"])
        .unwrap()
        .resolve(500., 120.)
        .unwrap();
    let plot = layout.panels().find(|p| p.kind == "plot").unwrap().id;
    let html = panes_wasm::render_html(&layout, |id| {
        Some(match id == plot {
            true => "<svg/>".into(),
            false => "<button/>".into(),
        })
    });
    assert_eq!(html.matches("<button/>").count(), 1);
    assert!(html.contains("left:250px;top:0px;width:250px;height:120px;overflow:auto\"><svg/>"));
}
