use panes_charts::*;
#[test]
fn ring_handles_wrap_correction_and_replay() {
    let mut h = History::new(4).unwrap();
    for x in [1., 4., 2., 3., 5., 6., 7.] {
        h.push(Sample::new(x, x)).unwrap();
    }
    h.push(Sample::new(5., 51.)).unwrap();
    h.push(Sample::gap(1.)).unwrap();
    assert_eq!(h.get(0).unwrap().x, 4.);
    assert_eq!(h.get(1).unwrap().value, Value::Known(51.));
    assert_eq!(h.len(), 4);
    let samples = h.visible(Domain::new(5., 6.).unwrap(), 30);
    assert_eq!(samples.len(), 2);
    assert_eq!(samples[1].x, 6.);
}
#[test]
fn dense_window_keeps_spikes_crossings_extrema_and_gaps() {
    let mut h = History::new(10_000).unwrap();
    let bytes = h.retained_bytes();
    for i in 0..30_000 {
        let v = match i {
            20_010 => -30.,
            20_012 => 90.,
            20_011 | 20_016 => f64::NAN,
            _ => 1.,
        };
        h.push(Sample::new(i as f64, v)).unwrap();
    }
    let samples = h.visible(Domain::new(20_000., 29_999.).unwrap(), 16);
    assert!(samples.len() <= 16 * 9);
    assert!(samples.contains(&Sample::new(20_010., -30.)));
    assert!(samples.contains(&Sample::new(20_012., 90.)));
    assert!(samples.contains(&Sample::gap(20_011.)));
    assert!(samples.contains(&Sample::gap(20_016.)));
    assert_eq!(bytes, h.retained_bytes());
}
#[test]
fn threshold_crossings_remain_inspectable_inside_one_column() {
    let mut h = History::new(128).unwrap();
    for i in 0..128 {
        h.push(match i {
            16 => Sample::gap(16.),
            _ => Sample::new(i as f64, (i % 2) as f64),
        })
        .unwrap();
    }
    let range = Domain::new(0., 127.).unwrap();
    let t = Threshold {
        label: "Hit",
        value: 1.,
        inclusive: true,
        side: Limit::Above,
    };
    assert!(h.visible(range, 1).len() <= 7);
    let transitions = h.crossings(range, t).collect::<Vec<_>>();
    assert_eq!(transitions.len(), 125);
    assert_eq!(transitions[0].x, 1.);
    assert!(!transitions.iter().any(|p| p.x == 17.));
    assert_eq!(
        h.crossings(
            range,
            Threshold {
                inclusive: false,
                ..t
            }
        )
        .count(),
        0
    );
}
