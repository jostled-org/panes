use panes::Rect;
use panes_charts::*;
fn bounds() -> Rect {
    Rect {
        x: 25.,
        y: 14.,
        w: 400.,
        h: 220.,
    }
}
#[test]
fn stacks_separate_signs_and_preserve_zero() {
    let a = [
        Sample::new(0., 2.),
        Sample::new(1., -2.),
        Sample::new(2., 0.),
    ];
    let b = [
        Sample::new(0., 6.),
        Sample::new(1., -3.),
        Sample::new(2., 0.),
    ];
    let series = [Series::new(1, "A", &a), Series::new(2, "B", &b)];
    for style in [Stack::Areas, Stack::Bars] {
        for (percent, minimum, maximum) in [(true, -100., 100.), (false, -5., 8.)] {
            let scene = Chart::new("Load", Kind::Stacked { style, percent }, &series)
                .resolve(bounds(), &DefaultLabels)
                .unwrap();
            assert_eq!(scene.y.end(), maximum);
            assert_eq!(scene.y.start(), minimum);
            assert_eq!(scene.targets.len(), 6);
            assert!(scene.marks.iter().all(Mark::finite));
        }
    }
}
#[test]
fn donut_slices_hidden_and_zero_total() {
    let data = [
        Sample::new(0., 0.),
        Sample::new(1., 1.),
        Sample::new(2., 99.),
    ];
    let mut series = [Series::new(5, "A", &data)];
    let s = Chart::new("D", Kind::Donut, &series)
        .resolve(bounds(), &DefaultLabels)
        .unwrap();
    for target in &s.targets[1..] {
        assert_eq!(s.hit(target.anchor).unwrap().id, target.id);
    }
    series[0].hidden = true;
    let s = Chart::new("D", Kind::Donut, &series)
        .resolve(bounds(), &DefaultLabels)
        .unwrap();
    assert!(s.targets.is_empty());
    series[0] = Series::new(5, "A", &data[..1]);
    let s = Chart::new("D", Kind::Donut, &series)
        .resolve(bounds(), &DefaultLabels)
        .unwrap();
    assert!(s.summary.contains("Zero total"));
}
#[test]
fn heatmap_represents_missing_cells() {
    let a = [Sample::new(0., 0.), Sample::gap(1.)];
    let series = [Series::new(7, "Quality", &a)];
    let mut c = Chart::new("Heat", Kind::Heatmap, &series);
    c.axis = Axis::Categories(&["A", "B", "C"]);
    let s = c.resolve(bounds(), &DefaultLabels).unwrap();
    assert_eq!(s.targets.len(), 3);
    assert_eq!(s.targets[0].value, Value::Known(0.));
    assert_eq!(s.targets[2].value, Value::Missing);
}
#[test]
fn gauge_reports_limits_and_unknown_states() {
    for (value, text) in [
        (Value::Unavailable, "Unavailable"),
        (Value::Known(110.), "Out of range"),
        (Value::Known(65.), "65 %"),
    ] {
        let mut c = Chart::new(
            "Capacity",
            Kind::Gauge {
                range: Domain::new(0., 100.).unwrap(),
                value,
            },
            &[],
        );
        c.unit = "%";
        let s = c.resolve(bounds(), &DefaultLabels).unwrap();
        assert!(s.summary.contains(text), "{}", s.summary);
    }
}
#[test]
fn topology_uses_node_ids_and_reports_invalid_links() {
    let nodes = [
        Node {
            id: 8,
            x: 0.,
            y: 1.,
            label: "Server",
            status: "ok",
        },
        Node {
            id: 7,
            x: 0.,
            y: 0.,
            label: "Hub",
            status: "offline",
        },
    ];
    let mut c = Chart::new(
        "Net",
        Kind::Topology {
            nodes: &nodes,
            links: &[],
        },
        &[],
    );
    c.selected = Some(Item::Node(7));
    let s = c.resolve(bounds(), &DefaultLabels).unwrap();
    assert!(s.selected().unwrap().description.contains("offline"));
    c.kind = Kind::Topology {
        nodes: &nodes,
        links: &[Link { from: 7, to: 5 }],
    };
    assert_eq!(
        c.resolve(bounds(), &DefaultLabels),
        Err(ChartError::UnknownNode(5))
    );
}
