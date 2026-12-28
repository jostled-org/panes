use panes::Rect;
use panes_widgets::{Action, Fit, Role};

#[test]
#[cfg(feature = "femtovg")]
fn text_fits_without_splitting_unicode() {
    use panes_widgets::fit_text;
    let width = |s: &str| Ok(s.chars().count() as f32);
    assert_eq!(fit_text("Café TV", 5., width).unwrap(), "Café…");
    assert_eq!(fit_text("鱼", 1., width).unwrap(), "鱼");
    assert_eq!(fit_text("long", 0., width).unwrap(), "");
}
#[test]
fn contain_and_cover_share_the_same_center() {
    let area = Rect {
        x: 12.,
        y: 40.,
        w: 200.,
        h: 120.,
    };
    let icon = Fit::Contain.bounds(area, (60, 60));
    let scene = Fit::Cover.bounds(area, (60, 60));
    assert_eq!((icon.w, icon.h, icon.center()), (120., 120., area.center()));
    assert_eq!(
        (scene.w, scene.h, scene.center()),
        (200., 200., area.center())
    );
}
#[test]
fn focus_moves_between_actions_without_changing_their_bounds() {
    let bounds = Rect::default();
    let a = Action::new(bounds, "Play", 1);
    let b = Action::new(bounds, "Edit", 2);
    assert_eq!(a.role(), Role::Button);
    assert_eq!(a.label, "Play");
    assert_eq!(a.bounds, bounds);
    assert!(a.needs_redraw(Some(1), Some(2)));
    assert!(!a.needs_redraw(Some(2), None));
    assert_eq!([a, b].iter().filter(|x| x.focused(Some(2))).count(), 1);
}

#[test]
fn only_the_selected_action_activates() {
    let a = Action::new(Rect::default(), "Play", 1);
    let b = Action::new(Rect::default(), "Edit", 2);
    assert_eq!(a.activate(None), None);
    assert_eq!(a.activate(Some(2)), None);
    assert_eq!(b.activate(Some(2)), Some(&b.key));
    assert!(a.needs_redraw(Some(1), Some(2)));
    assert!(b.needs_redraw(Some(1), Some(2)));
    assert!(!b.needs_redraw(Some(2), Some(2)));
    assert!(b.needs_redraw(Some(2), None));
    assert!(a.needs_redraw(None, Some(1)));
}

#[test]
fn empty_images_and_destinations_have_no_area() {
    let area = Rect {
        x: 25.,
        y: 70.,
        w: 60.,
        h: 90.,
    };
    for fit in [Fit::Contain, Fit::Cover] {
        assert_eq!(fit.bounds(area, (0, 60)), Rect::default());
        assert_eq!(fit.bounds(area, (30, 0)), Rect::default());
        assert_eq!(
            fit.bounds(Rect { w: 0., ..area }, (30, 60)),
            Rect::default()
        );
        assert_eq!(
            fit.bounds(Rect { h: 0., ..area }, (30, 60)),
            Rect::default()
        );
    }
}

#[test]
fn browser_measurement_handles_unicode_and_propagates_errors() {
    use panes_widgets::fit_text_with;
    let width = |s: &str| Ok::<_, ()>(s.chars().count() as f32);
    assert_eq!(fit_text_with("📻 音楽", 3., width).unwrap(), "📻…");
    assert_eq!(fit_text_with("long", 1., width).unwrap(), "");
    assert_eq!(
        fit_text_with("long", 2., |_| Err("measure")),
        Err("measure")
    );
}
