use panes::Rect;
use panes_charts::*;
#[test]
fn neighboring_capacity_readings_remain_distinct_in_hits_and_labels() {
    let base = 1u64 << 53;
    let samples = [Sample::bytes(0., base), Sample::bytes(1., base + 1)];
    let series = [Series::new(u64::MAX, "Capacity", &samples)];
    let mut chart = Chart::new("Bytes", Kind::Line, &series);
    chart.byte_origin = base;
    chart.unit = "B";
    chart.thresholds = &[Threshold {
        label: "over",
        value: 1.,
        inclusive: true,
        side: Limit::Above,
    }];
    let scene = chart
        .resolve(
            Rect {
                x: 10.,
                y: 10.,
                w: 640.,
                h: 240.,
            },
            &DefaultLabels,
        )
        .unwrap();
    let a = scene.find(Item::Sample(u64::MAX, 0.)).unwrap();
    let b = scene.find(Item::Sample(u64::MAX, 1.)).unwrap();
    assert_ne!(a.anchor.y, b.anchor.y);
    assert!(a.description.contains("9007199254740992 B · over clear"));
    assert!(b.description.contains("9007199254740993 B · over active"));
    assert_eq!(scene.hit(b.anchor).unwrap().value, Value::Bytes(base + 1));
}
