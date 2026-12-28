use panes::Rect;
use panes_charts::*;

fn panel() -> Rect {
    Rect {
        x: 19.,
        y: 31.,
        w: 420.,
        h: 180.,
    }
}
#[test]
fn line_breaks_sort_last_wins_and_round_trip() {
    let data = [
        Sample::new(3., 2.),
        Sample::new(1., -9.),
        Sample::new(1., 4.),
        Sample::new(2., f64::NAN),
        Sample::new(4., -1.),
    ];
    let series = [Series::new(9, "Load", &data)];
    let mut chart = Chart::new("Traffic", Kind::Line, &series);
    chart.axis = Axis::Time;
    let scene = chart.resolve(panel(), &DefaultLabels).unwrap();
    assert_eq!(scene.targets.len(), 4);
    assert_eq!(scene.targets[0].value, Value::Known(4.));
    assert_eq!(scene.targets[1].value, Value::Missing);
    assert_eq!(
        scene
            .marks
            .iter()
            .filter(|m| m.color == scene.theme.series[1] && matches!(m.shape, Shape::Line(..)))
            .count(),
        1
    );
    for target in &scene.targets {
        let point = target.anchor;
        assert!((scene.x_value(point.x) - target.x).abs() < 1e-5);
        assert_eq!(scene.hit(point).unwrap().id, target.id);
    }
    assert!(scene.hit(Point { x: 0., y: 0. }).is_none());
}
#[test]
fn invalid_domains_and_empty_tiny_or_constant_data() {
    for (a, b) in [(0., 0.), (5., -2.), (f64::NAN, 7.), (1., f64::INFINITY)] {
        assert!(Domain::new(a, b).is_err());
    }
    for data in [
        &[][..],
        &[Sample::new(2., 0.)],
        &[Sample::new(1., -2.), Sample::new(2., -2.)],
    ] {
        let series = [Series::new(1, "A", data)];
        for bounds in [
            panel(),
            Rect {
                w: 1.,
                h: 1.,
                ..panel()
            },
            Rect::default(),
        ] {
            let s = Chart::new("A", Kind::Sparkline, &series)
                .resolve(bounds, &DefaultLabels)
                .unwrap();
            assert!(s.marks.iter().all(|m| m.finite()));
            assert!(s.ticks.is_empty());
        }
    }
}
#[test]
fn labels_measurement_ranges_and_stable_identity() {
    let data = [Sample::new(0., 2.), Sample::new(1., 0.)];
    let mut series = [
        Series::new(3, "First", &data),
        Series::new(8, "Second", &data),
    ];
    let first = Chart::new("Bars", Kind::Bar(Orientation::Horizontal), &series)
        .resolve(panel(), &DefaultLabels)
        .unwrap();
    let id = first.targets[0].id;
    series.reverse();
    let mut c = Chart::new("Bars", Kind::Bar(Orientation::Horizontal), &series);
    c.axis = Axis::Categories(&["East", "West"]);
    c.selected = Some(id);
    c.theme = Theme::light();
    let s = c.resolve(panel(), &DefaultLabels).unwrap();
    assert_eq!(s.selected().unwrap().id, id);
    assert!(s.ticks.iter().any(|t| &*t.label == "East"));
    assert!(
        s.targets
            .iter()
            .all(|t| s.plot.contains(t.anchor.x, t.anchor.y))
    );
    assert!(s.summary.contains("First"));
}

#[test]
fn zoom_keeps_segments_crossing_both_edges_but_never_bridges_a_gap() {
    let mut samples = [Sample::new(0., 2.), Sample::new(10., 8.)];
    for has_gap in [false, true] {
        if has_gap {
            samples[1] = Sample::gap(10.)
        }
        let series = [Series::new(2, "A", &samples)];
        let mut c = Chart::new("Load", Kind::Line, &series);
        c.x_range = Some(Domain::new(2., 8.).unwrap());
        let s = c.resolve(panel(), &DefaultLabels).unwrap();
        let line = s
            .marks
            .iter()
            .find(|m| m.color == c.theme.color(2) && matches!(m.shape, Shape::Line(..)));
        assert_eq!(line.is_some(), !has_gap);
        assert!(s.targets.is_empty());
    }
}

#[test]
fn clipped_annotations_do_not_create_phantom_hit_targets() {
    let mut c = Chart::new("Load", Kind::Line, &[]);
    let annotations = [
        Annotation::Text {
            x: -2.,
            y: 1.,
            text: "offscreen",
        },
        Annotation::Interval {
            range: Domain::new(-10., -9.).unwrap(),
            label: "expired",
        },
    ];
    c.annotations = &annotations;
    let s = c.resolve(panel(), &DefaultLabels).unwrap();
    assert!(s.targets.is_empty());
}
