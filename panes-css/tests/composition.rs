#[test]
fn one_layout_hosts_distinct_panel_content() {
    let layout = panes::Layout::row(["control", "plot"]).unwrap();
    let resolved = layout.resolve(500., 120.).unwrap();
    let plot = resolved.panels().find(|p| p.kind == "plot").unwrap().id;
    let html = panes_css::render_html(&layout, |id| {
        Some(match id == plot {
            true => "<svg/>".into(),
            false => "<button/>".into(),
        })
    });
    assert_eq!(html.matches("<button/>").count(), 1);
    assert!(html.contains("data-pane=\"plot\"><svg/>"));
}
