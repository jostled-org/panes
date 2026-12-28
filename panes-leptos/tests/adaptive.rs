use panes::{Layout, fixed, grow};
use panes_css::AdaptiveCssError;
use panes_leptos::{AdaptivePanelError, scoped_adaptive_css, scoped_css};

#[test]
fn one_scope_contains_all_breakpoints_and_stops_at_nested_layouts() {
    let compact = Layout::row_with([("rail", fixed(0.)), ("work", grow(1.))]).unwrap();
    let wide = Layout::row_with([("rail", fixed(192.)), ("work", grow(1.))]).unwrap();
    let stacked = Layout::col(["rail", "work"]).unwrap();
    let css = scoped_adaptive_css(&[(0, &stacked), (480, &compact), (800, &wide)], 42).unwrap();
    assert!(css.starts_with(r#"@scope ([data-panes="42"]) to ([data-panes]) {"#));
    assert_eq!(css.matches("@scope").count(), 1);
    assert!(css.contains("@media (max-width: 479px)"));
    assert!(css.contains("@media (min-width: 480px) and (max-width: 799px)"));
    assert!(css.contains("@media (min-width: 800px)"));
    assert!(css.contains("flex-basis: 192px"));
    assert_eq!(
        scoped_adaptive_css(&[(0, &wide)], 42).unwrap(),
        scoped_css(&wide, 42)
    );
}

#[test]
fn invalid_widths_reach_the_host_with_their_original_index() {
    let layout = Layout::row(["a"]).unwrap();
    assert_eq!(scoped_adaptive_css(&[], 9), Err(AdaptivePanelError::Empty));
    for width in [500, 600] {
        assert_eq!(
            scoped_adaptive_css(&[(0, &layout), (600, &layout), (width, &layout)], 9),
            Err(AdaptivePanelError::Breakpoint(
                AdaptiveCssError::UnsortedOrDuplicate {
                    index: 2,
                    previous_width: 600,
                    width,
                }
            ))
        );
    }
}

#[test]
fn incompatible_wrappers_or_panel_identities_are_rejected() {
    let original = Layout::row(["a", "b"]).unwrap();
    let nested = Layout::build_row(|root| {
        root.col(|col| {
            col.panel("a");
            col.panel("b");
        });
    })
    .unwrap();
    for changed in [
        Layout::row(["b", "a"]).unwrap(),
        Layout::row(["a", "c"]).unwrap(),
        Layout::row(["a"]).unwrap(),
        nested,
    ] {
        assert_eq!(
            scoped_adaptive_css(&[(0, &original), (600, &changed)], 2),
            Err(AdaptivePanelError::Incompatible { index: 1 })
        );
    }
}

#[test]
fn identical_css_selectors_cannot_swap_panel_ids_or_parents() {
    let mut builder = panes::LayoutBuilder::new();
    let b = builder.panel("b").unwrap();
    let a = builder.panel("a").unwrap();
    builder
        .row(|row| {
            row.add(a);
            row.add(b);
        })
        .unwrap();
    let swapped_ids = builder.build().unwrap();
    let original = Layout::row(["a", "b"]).unwrap();
    let grouped = Layout::build_row(|root| {
        root.col(|col| {
            col.panel("a");
            col.panel("b");
        });
    })
    .unwrap();
    let ungrouped = Layout::build_row(|root| {
        root.col(|col| {
            col.panel("a");
        });
        root.panel("b");
    })
    .unwrap();
    for (first, second) in [(original, swapped_ids), (grouped, ungrouped)] {
        assert_eq!(
            scoped_adaptive_css(&[(0, &first), (800, &second)], 2),
            Err(AdaptivePanelError::Incompatible { index: 1 })
        );
    }
}
