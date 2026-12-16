use panes::runtime::LayoutRuntime;
use panes::{
    AnchorFailure, Layout, Overlay, PaneError, PanelEntry, PanelId, Rect, ResolvedLayout,
    ViewportError,
};
use panes_femtovg::{FemtoVgFrame, resolve, resolve_layout};

fn panel<'a>(entry: PanelEntry<'a, &Rect>) -> (PanelId, &'a str, usize, Rect) {
    (entry.id, entry.kind, entry.kind_index, *entry.rect)
}

fn check_panels(frame: &FemtoVgFrame<'_>, layout: &ResolvedLayout) {
    assert!(frame.panels().map(panel).eq(layout.panels().map(panel)));
    for entry in layout.panels() {
        assert_eq!(frame.get(entry.id), Some(entry.rect));
    }
    assert_eq!(frame.get(PanelId::from_raw(9999)), None);
}

#[test]
fn stateless_frame_matches_layout() {
    let layout = Layout::row(["z", "a", "z"]).unwrap();
    let expected = layout.resolve(321.5, 120.0).unwrap();
    let frame = resolve_layout(&layout, 321.5, 120.0).unwrap();
    check_panels(&frame, &expected);
    assert_eq!(frame.panels().count(), 3);
    assert_eq!(frame.overlays().count(), 0);
    assert!(frame.overlay_failures().is_empty());
    assert!(frame.diff().is_none());
    assert!(frame.inner().is_none());
}

#[test]
fn runtime_frame_matches_each_diff() {
    let mut core = Layout::split("z", "a").into_runtime().unwrap();
    let mut runtime = Layout::split("z", "a").into_runtime().unwrap();
    for (index, width) in [300.0, 300.0, 600.5].into_iter().enumerate() {
        let expected = core.resolve(width, 200.0).unwrap();
        let frame = resolve(&mut runtime, width, 200.0).unwrap();
        check_panels(&frame, expected.layout());
        check_panels(&frame, frame.inner().unwrap().layout());
        let diff = frame.diff().unwrap();
        let reference = core.last_diff();
        assert_eq!(diff.added, reference.added);
        assert_eq!(diff.removed, reference.removed);
        assert_eq!(diff.moved, reference.moved);
        assert_eq!(diff.resized, reference.resized);
        assert_eq!(diff.unchanged, reference.unchanged);
        assert_eq!(
            [diff.added.len(), diff.unchanged.len(), diff.resized.len()][index],
            2
        );
    }
}

fn overlay_runtime() -> Result<LayoutRuntime, PaneError> {
    let mut runtime = Layout::split("editor", "editor").into_runtime()?;
    for kind in ["z-menu", "a-tip", "hidden"] {
        runtime.add_overlay(kind, Overlay::center().fixed(60.0, 40.0))?;
    }
    runtime.set_overlay_visible("hidden", false);
    runtime.add_overlay("tooltip", Overlay::above("editor").fixed(30.0, 15.0))?;
    Ok(runtime)
}

#[test]
fn overlays_preserve_order_and_anchor_failures() {
    let mut runtime = overlay_runtime().unwrap();
    let failed = runtime.overlay("tooltip").unwrap().id();
    let expected = overlay_runtime().unwrap().resolve(300.0, 200.0).unwrap();
    let frame = resolve(&mut runtime, 300.0, 200.0).unwrap();
    assert!(frame.overlays().map(|e| e.kind).eq(["z-menu", "a-tip"]));
    assert!(
        frame
            .overlays()
            .map(|e| (e.id, e.kind, e.rect))
            .eq(expected.layout().overlays().map(|e| (e.id, e.kind, e.rect)))
    );
    assert_eq!(
        frame.overlay_failures(),
        expected.layout().overlay_failures()
    );
    assert_eq!(
        frame.overlay_failures(),
        &[(failed, "tooltip".into(), AnchorFailure::KindAmbiguous)]
    );

    runtime.set_overlay_visible("tooltip", false);
    let next = resolve(&mut runtime, 300.0, 200.0).unwrap();
    assert!(next.overlay_failures().is_empty());
}

#[test]
fn resolve_preserves_viewport_errors() {
    let layout = Layout::row(["a", "b"]).unwrap();
    let mut runtime = Layout::split("a", "b").into_runtime().unwrap();
    for result in [
        resolve_layout(&layout, -1.0, 20.0),
        resolve(&mut runtime, -1.0, 20.0),
    ] {
        assert!(matches!(
            result,
            Err(PaneError::InvalidViewport(ViewportError::IsNegative))
        ));
    }
}
