use panes::Rect;
use panes_widgets::*;
use time::{Duration, OffsetDateTime};

#[test]
fn text_input_tracks_composition_validation_and_cancel() {
    let mut edit = TextInput::single("a魚b");
    assert_eq!(edit.select(1..2), Err(ControlError::InvalidSelection));
    edit.select(1..4).unwrap();
    edit.compose("か").unwrap();
    edit.compose("かな").unwrap();
    assert_eq!(edit.commit(|_| true), Err(ControlError::Composing));
    edit.finish_composition("仮名").unwrap();
    assert_eq!(edit.text(), "a仮名b");
    assert_eq!(
        edit.commit(|s| s.len() < 3),
        Err(ControlError::InvalidValue)
    );
    assert_eq!(edit.state(), State::Invalid);
    edit.cancel();
    assert_eq!(edit.text(), "a魚b");
    edit.replace_selection("!").unwrap();
    assert_eq!(edit.commit(|_| true).unwrap(), "a魚b!");
    edit.set_read_only(true);
    assert_eq!(edit.replace_selection("x"), Err(ControlError::ReadOnly));
    assert_eq!(edit.state(), State::ReadOnly);
}

#[test]
fn password_never_exposes_a_secret_through_presentation_or_debug() {
    let edit = TextInput::password("sëcret");
    assert_eq!(edit.display(), "••••••");
    let node = edit.node(9, Rect::default(), "Password");
    assert_eq!(node.kind, Kind::Password);
    assert_eq!(node.value(), None);
    assert_eq!(node.name, "Password");
    assert!(!format!("{edit:?}{node:?}").contains("sëcret"));
}

#[test]
fn text_area_wraps_and_scrolls_without_losing_the_draft() {
    let mut edit = TextInput::multiline("A\nB\nCafé");
    edit.replace_selection("\nD").unwrap();
    let lines = edit
        .visible_lines(2., 2, 99, |s| Ok::<_, ()>(s.chars().count() as f32))
        .unwrap();
    assert_eq!(lines, ["fé", "D"]);
    assert_eq!(
        edit.commit(|s| s.lines().count() < 4),
        Err(ControlError::InvalidValue)
    );
    edit.cancel();
    assert_eq!(edit.text(), "A\nB\nCafé");
    assert!(TextInput::single("a").replace_selection("\n").is_err());
}

#[test]
fn numeric_input_preserves_incomplete_edits_and_validates_decimal_steps() {
    let mut number = NumericInput::new(Scale::new(-100, 300, 25).unwrap(), 2, 0).unwrap();
    for (input, err) in [
        ("-", ControlError::InvalidValue),
        ("1.222", ControlError::Precision),
        ("1.01", ControlError::OffStep),
        ("3.25", ControlError::OutOfBounds),
    ] {
        number.edit(input);
        assert_eq!(number.commit(), Err(err));
        assert_eq!(number.draft(), input);
    }
    number.edit("-0.75");
    assert_eq!(number.commit(), Ok(-75));
    number.edit("0.");
    number.cancel();
    assert_eq!(number.draft(), "-0.75");
}

#[test]
fn slider_snaps_clamps_and_uses_nonzero_track_origin() {
    assert!(Scale::new(1, 9, 0).is_err());
    let mut slider = Slider::new(Scale::new(10, 30, 5).unwrap(), 15).unwrap();
    let rect = Rect {
        x: 50.,
        y: 20.,
        w: 100.,
        h: 12.,
    };
    assert_eq!(slider.drag(rect, 104.), Some(20));
    assert_eq!(slider.adjust(Direction::Right), Some(25));
    assert_eq!(slider.drag(rect, 300.), Some(30));
    assert_eq!(slider.adjust(Direction::Up), None);
    assert_eq!(slider.drag(Rect::default(), 4.), None);
    assert_eq!(slider.drag(rect, 0.), Some(10));
}

#[test]
fn date_time_requires_an_explicit_offset_and_compares_instants() {
    let start = OffsetDateTime::UNIX_EPOCH;
    let mut picker = DateTimePicker::new(start, start + Duration::days(1), start).unwrap();
    assert!(picker.type_value("1970-01-01T12:00:00").is_err());
    assert!(picker.type_value("1970-02-30T12:00:00Z").is_err());
    picker.type_value("1970-01-01T05:30:00+05:30").unwrap();
    assert_eq!(picker.value(), start);
    assert_eq!(picker.value().offset().whole_minutes(), 330);
    picker.advance(Duration::hours(24)).unwrap();
    assert_eq!(
        picker.advance(Duration::minutes(1)),
        Err(ControlError::OutOfBounds)
    );
    assert_eq!(picker.value(), start + Duration::days(1));
}

#[test]
fn soft_wrap_preserves_indentation_and_trailing_whitespace() {
    let edit = TextInput::multiline("  é  b  \n  ");
    let lines = edit
        .visible_lines(3., 10, 0, |s| Ok::<_, ()>(s.chars().count() as f32))
        .unwrap();
    assert_eq!(lines.concat(), "  é  b    ");
    assert!(lines.iter().all(|line| line.chars().count() <= 3));
}
