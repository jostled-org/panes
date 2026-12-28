use panes_widgets::*;

#[test]
fn toast_announces_each_message_once_in_queue_order() {
    let mut q = Toasts::default();
    q.push(1, "Saved");
    q.push(2, "Ready");
    assert_eq!(q.announce(), Some("Saved"));
    assert_eq!(q.announce(), None);
    assert_eq!(q.current(), Some((1, "Saved")));
    q.dismiss(1);
    assert_eq!(q.announce(), Some("Ready"));
    q.dismiss(2);
    assert_eq!(q.current(), None);
}

#[test]
fn badge_and_empty_states_have_text_and_recovery() {
    assert_eq!(
        Badge {
            tone: Tone::Error,
            text: "Offline"
        }
        .text,
        "Offline"
    );
    let empty = EmptyState::no_data(None);
    let filtered = EmptyState::no_matches(Some(42));
    assert_ne!(empty.message, filtered.message);
    assert_eq!(filtered.recover(), Some(42));
    assert_eq!(empty.recover(), None);
}

#[test]
fn progress_and_loading_respect_reduced_motion() {
    let progress = Progress::determinate(4, 8).unwrap();
    assert_eq!(progress.value().as_deref(), Some("50%"));
    assert!(Progress::determinate(2, 0).is_err());
    assert_eq!(Progress::Indeterminate.value(), None);
    let loading = Loading::new(true);
    assert_eq!(loading.phase(400), loading.phase(800));
    assert_ne!(
        Loading::new(false).phase(400),
        Loading::new(false).phase(800)
    );
    assert_eq!(loading.state(), State::Busy);
}

#[test]
fn metrics_distinguish_missing_and_zero_with_units_change_and_age() {
    let metric = Metric {
        value: Some(0.),
        unit: "ms",
        change: Some(2.),
        age_seconds: Some(15),
    };
    assert_eq!(metric.format(1).as_ref(), "0.0 ms (+2.0) · 15s ago");
    assert_eq!(
        Metric {
            value: None,
            ..metric
        }
        .format(1)
        .as_ref(),
        "Unavailable"
    );
}

#[test]
fn key_value_list_aligns_and_preserves_names_even_when_narrow() {
    let pairs = [("Name", Some("Station sequence")), ("Location", None)];
    let rows = key_values(&pairs, 12., |s| Ok::<_, ()>(s.chars().count() as f32)).unwrap();
    assert_eq!(rows[0].value_x, rows[1].value_x);
    assert!(rows[0].value.ends_with('…'));
    assert_eq!(rows[1].value, "—");
    assert_eq!(rows[1].name, "Location");
}
