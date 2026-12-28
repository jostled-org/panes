use panes::Rect;
use panes_charts::*;
fn rect(w: f32) -> Rect {
    Rect {
        x: 26.,
        y: 18.,
        w,
        h: 200.,
    }
}
#[test]
fn range_validation_linking_drag_and_history() {
    let history = Domain::new(0., 100.).unwrap();
    let mut view = Window::new(history);
    view.apply(Command::Preset(30.)).unwrap();
    assert_eq!(view.range().start(), 70.);
    assert!(view.apply(Command::Adjust(Handle::Start, 31.)).is_err());
    assert!(view.apply(Command::Pan(10.)).is_err());
    view.apply(Command::Adjust(Handle::Start, -10.)).unwrap();
    let selector = Chart::new("Window", Kind::Selector(view), &[])
        .resolve(rect(440.), &DefaultLabels)
        .unwrap();
    view.drag(
        &selector,
        Handle::Both,
        selector.plot.x + selector.plot.w * 0.5,
        selector.plot.x + selector.plot.w * 0.25,
    )
    .unwrap();
    assert_eq!(view.mode(), Mode::Fixed);
    let range = view.range();
    assert!(view.update(Domain::new(20., 130.).unwrap()));
    assert!(!view.update(Domain::new(60., 160.).unwrap()));
    assert_eq!(view.range(), range);
    view.apply(Command::Latest).unwrap();
    assert_eq!(view.range().end(), 160.);
    view.apply(Command::Zoom {
        center: 140.,
        factor: 2.,
    })
    .unwrap();
    assert_eq!(view.range().span(), 20.);
    assert!(view.apply(Command::Cursor(Some(140.))).unwrap());
    assert!(!view.apply(Command::Cursor(Some(140.))).unwrap());
    view.apply(Command::Reset).unwrap();
    assert_eq!(view.range(), view.history());
}
#[test]
fn linked_inspection_and_quality_markers() {
    let samples = [
        Sample::new(1., 0.),
        Sample::gap(2.),
        Sample {
            x: 3.,
            value: Value::Stale(10.),
        },
    ];
    let series = [Series::new(1, "Load", &samples)];
    let mut chart = Chart::new("CPU", Kind::Line, &series);
    chart.cursor = Some(3.);
    chart.thresholds = &[Threshold {
        label: "Hot",
        value: 10.,
        side: Limit::Above,
        inclusive: true,
    }];
    chart.events = &[
        Event {
            id: 2,
            time: 2.,
            category: "IO",
            severity: "Warn",
            details: "Full",
        },
        Event {
            id: 3,
            time: 2.,
            category: "IO",
            severity: "Error",
            details: "Offline",
        },
    ];
    chart.annotations = &[Annotation::Text {
        x: 2.,
        y: 1.,
        text: "Probe",
    }];
    for w in [180., 820.] {
        let s = chart.resolve(rect(w), &DefaultLabels).unwrap();
        let point = s.nearest(1, 3.).unwrap();
        let mut state = Inspection::default();
        assert_eq!(
            state.route(&s, Input::Touch(point.anchor)).unwrap().id,
            point.id
        );
        assert!(point.description.contains("Stale · Hot active"));
        assert_eq!(
            s.legend[0].description.as_deref(),
            Some(point.description.as_ref())
        );
        assert_eq!(
            s.find(Item::Event(2)).unwrap().anchor,
            s.find(Item::Event(3)).unwrap().anchor
        );
        assert!(s.summary.contains("Probe"));
        let p = s.project(1.25, 3.5);
        let (x, y) = s.unproject(p);
        assert!((x - 1.25).abs() < 1e-5 && (y - 3.5).abs() < 1e-5);
    }
}

#[test]
fn selector_routes_drag_and_keyboard_in_domain_units() {
    let mut view = Window::new(Domain::new(0., 100.).unwrap());
    view.apply(Command::Absolute(Domain::new(10., 60.).unwrap()))
        .unwrap();
    let s = Chart::new("Window", Kind::Selector(view), &[])
        .resolve(rect(500.), &DefaultLabels)
        .unwrap();
    let start = s.find(Item::Handle(Handle::Start)).unwrap().anchor;
    let end = Point::new(start.x + s.plot.w * 0.1, start.y);
    let drag = s.range_drag(start, end).unwrap();
    view.apply(drag).unwrap();
    assert!((view.range().start() - 20.).abs() < 1e-4);
    assert_eq!(view.range().end(), 60.);
    let p = s.project(40., 0.5);
    view.apply(
        s.range_drag(p, Point::new(p.x + s.plot.w * 0.1, p.y))
            .unwrap(),
    )
    .unwrap();
    assert!((view.range().end() - 70.).abs() < 1e-4);
    assert!(s.range_drag(Point::default(), end).is_none());
}
