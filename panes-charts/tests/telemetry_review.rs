use panes::Rect;
use panes_charts::*;

const AREA: Rect = Rect {
    x: 15.,
    y: 15.,
    w: 600.,
    h: 200.,
};

fn resolve(kind: Kind<'_>, data: &[Sample]) -> Result<Scene, ChartError> {
    let series = [Series::new(1, "Pool", data)];
    Chart::new("Usage", kind, &series).resolve(AREA, &DefaultLabels)
}

#[test]
fn distinguishes_no_readings_from_a_measured_zero_total() {
    let data = [
        Sample::gap(0.),
        Sample {
            x: 1.,
            value: Value::Unavailable,
        },
    ];
    let unavailable = resolve(Kind::Donut, &data).unwrap();
    let zero = resolve(Kind::Donut, &[Sample::new(0., 0.), Sample::new(1., 0.)]).unwrap();
    assert!(zero.summary.contains("Zero total"));
    assert!(
        !unavailable.summary.contains("Zero total"),
        "{}",
        unavailable.summary
    );
}

#[test]
fn stale_interval_survives_downsampling_a_flat_series() {
    let mut h = History::new(8).unwrap();
    for i in 0..8 {
        let value = match i {
            2..=5 => Value::Stale(42.),
            _ => Value::Known(42.),
        };
        h.push(Sample { x: i.into(), value }).unwrap();
    }
    let points = h.visible(Domain::new(0., 7.).unwrap(), 1);
    assert!(
        points.iter().any(|p| matches!(p.value, Value::Stale(_))),
        "{points:?}"
    );
}

#[test]
fn a_visible_line_segment_is_not_announced_as_no_data() {
    let samples = [Sample::new(0., 2.), Sample::new(10., 8.)];
    let series = [Series::new(1, "Pool", &samples)];
    let mut c = Chart::new("Load", Kind::Line, &series);
    c.x_range = Some(Domain::new(2., 8.).unwrap());
    let s = c.resolve(AREA, &DefaultLabels).unwrap();
    assert!(
        s.marks
            .iter()
            .any(|m| m.color == c.theme.color(1) && matches!(m.shape, Shape::Line(..)))
    );
    assert!(!s.summary.contains("No data"), "{}", s.summary);
}

#[test]
fn empty_series_with_a_threshold_still_announces_no_data() {
    let mut c = Chart::new("Load", Kind::Line, &[]);
    c.thresholds = &[Threshold {
        label: "High",
        value: 0.7,
        side: Limit::Above,
        inclusive: true,
    }];
    let s = c.resolve(AREA, &DefaultLabels).unwrap();
    assert!(s.summary.contains("No data"), "{}", s.summary);
}

#[test]
fn a_corrected_sample_can_be_inspected_again_at_the_same_key() {
    let a = resolve(Kind::Line, &[Sample::new(5., 10.)]).unwrap();
    let b = resolve(Kind::Line, &[Sample::new(5., 90.)]).unwrap();
    let mut inspector = Inspection::default();
    let first = inspector
        .route(&a, Input::Hover(a.targets[0].anchor))
        .unwrap();
    assert_eq!(first.value, Value::Known(10.));
    let next = inspector.route(&b, Input::Hover(b.targets[0].anchor));
    assert_eq!(next.map(|t| t.value), Some(Value::Known(90.)));
}

#[test]
fn stale_edges_survive_ring_wrap_and_can_be_corrected() {
    let mut history = History::new(9).unwrap();
    for tick in 0..14 {
        let value = match tick {
            8..=10 => Value::Stale(4.),
            _ => Value::Known(4.),
        };
        history
            .push(Sample {
                x: tick.into(),
                value,
            })
            .unwrap();
    }
    let range = Domain::new(5., 13.).unwrap();
    let stale = |history: &History| {
        history
            .visible(range, 1)
            .iter()
            .filter(|s| matches!(s.value, Value::Stale(_)))
            .map(|s| s.x)
            .collect::<Vec<_>>()
    };
    assert_eq!(stale(&history), [8., 10.]);
    history.push(Sample::new(8., 4.)).unwrap();
    assert_eq!(stale(&history), [9., 10.]);
    history.push(Sample::gap(9.)).unwrap();
    assert!(history.visible(range, 1).contains(&Sample::gap(9.)));
}

#[test]
fn an_unmeasured_donut_preserves_quality_without_a_percentage() {
    let scene = resolve(Kind::Donut, &[Sample::gap(0.)]).unwrap();
    assert!(scene.summary.contains("No data"));
    assert_eq!(scene.targets[0].value, Value::Missing);
    assert!(!scene.targets[0].description.contains('%'));
}

#[test]
fn annotation_and_event_targets_do_not_fill_a_gap() {
    let samples = [Sample::new(0., 1.), Sample::gap(3.), Sample::new(10., 4.)];
    let series = [Series::new(1, "Rack", &samples)];
    let mut chart = Chart::new("Load", Kind::Area { baseline: 0. }, &series);
    chart.x_range = Some(Domain::new(2., 8.).unwrap());
    chart.annotations = &[Annotation::Reference {
        y: 1.,
        label: "Base",
    }];
    chart.events = &[Event {
        id: 35,
        time: 6.,
        category: "Link",
        severity: "Info",
        details: "OK",
    }];
    let scene = chart.resolve(AREA, &DefaultLabels).unwrap();
    assert!(scene.find(Item::Event(35)).is_some());
    assert!(scene.summary.contains("No data"), "{}", scene.summary);
}

#[test]
fn one_dense_column_retains_spikes_stale_edges_and_every_intervening_break() {
    let mut history = History::new(20).unwrap();
    let values = [
        Value::Known(2.),
        Value::Missing,
        Value::Stale(2.),
        Value::Missing,
        Value::Known(-20.),
        Value::Missing,
        Value::Known(30.),
        Value::Missing,
        Value::Stale(2.),
        Value::Missing,
        Value::Known(2.),
    ];
    let source: Vec<_> = values
        .into_iter()
        .enumerate()
        .map(|(tick, value)| Sample {
            x: tick as f64,
            value,
        })
        .collect();
    for &sample in &source {
        history.push(sample).unwrap()
    }
    assert_eq!(history.visible(Domain::new(0., 10.).unwrap(), 1), source);
}

#[test]
fn an_offscreen_line_and_a_visible_reference_do_not_count_as_measurements() {
    let samples = [Sample::new(0., 40.), Sample::new(10., 70.)];
    let series = [Series::new(1, "Rack", &samples)];
    let mut chart = Chart::new("Load", Kind::Line, &series);
    chart.x_range = Some(Domain::new(2., 8.).unwrap());
    chart.y_range = Some(Domain::new(0., 10.).unwrap());
    chart.annotations = &[Annotation::Reference {
        y: 5.,
        label: "Base",
    }];
    let scene = chart.resolve(AREA, &DefaultLabels).unwrap();
    assert!(scene.summary.contains("No data"), "{}", scene.summary);
    assert!(scene.find(Item::Annotation(0)).is_some());
}
