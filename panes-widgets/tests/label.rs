use panes_widgets::{Alignment, Label, TextFlow, TextInput};
use std::{borrow::Cow, cell::Cell};

fn lines(text: &str, width: usize, flow: TextFlow) -> Vec<Cow<'_, str>> {
    let Ok(lines) = Label::new(text, Alignment::Start).lines::<std::convert::Infallible>(
        width as f32,
        flow,
        |s| Ok(s.chars().count() as f32),
    );
    lines
}

#[test]
fn wrapping_probes_near_the_line_break() {
    for (width, repeats, expected_lines) in [(1000., 80, 1), (20., 800, 200)] {
        let text = "word ".repeat(repeats);
        let calls = Cell::new(0);
        let measured = Cell::new(0);
        let result = Label::new(&text, Alignment::Start)
            .lines(width, TextFlow::Wrap, |s| {
                calls.set(calls.get() + 1);
                measured.set(measured.get() + s.len());
                Ok::<_, ()>(s.len() as f32)
            })
            .unwrap();
        assert_eq!(result.len(), expected_lines);
        assert!(calls.get() <= 12 * expected_lines, "{} calls", calls.get());
        assert!(
            measured.get() <= text.len() * 10,
            "{} bytes",
            measured.get()
        );
        assert!(result.iter().all(|line| matches!(line, Cow::Borrowed(_))));
    }
}

#[test]
fn wrap_keeps_word_boundaries_unicode_and_editor_spaces() {
    assert_eq!(lines("a bb c", 4, TextFlow::Wrap), ["a bb", "c"]);
    assert_eq!(lines("a bbb", 4, TextFlow::Wrap), ["a", "bbb"]);
    assert_eq!(lines("📻界é🙂Z", 2, TextFlow::Wrap), ["📻界", "é🙂", "Z"]);
    assert_eq!(lines("📻界", 0, TextFlow::Wrap), ["📻", "界"]);
    assert_eq!(
        lines("ab\u{2003}cde\n\n", 4, TextFlow::Wrap),
        ["ab", "cde", "", ""]
    );
    let input = TextInput::multiline("a  bcd\n\n");
    let visible = input
        .visible_lines(4., 10, 0, |s| Ok::<_, ()>(s.len() as f32))
        .unwrap();
    assert_eq!(visible, ["a  ", "bcd", "", ""]);
}

#[test]
fn clamp_marks_only_hidden_content() {
    use TextFlow::Clamp;
    assert!(lines("text", 4, Clamp(0)).is_empty());
    assert_eq!(lines("", 4, Clamp(1)), [""]);
    assert_eq!(lines("one two", 4, Clamp(2)), ["one", "two"]);
    assert_eq!(lines("one two three", 4, Clamp(2)), ["one", "two…"]);
    assert_eq!(lines("one\n世界📻\nnext", 3, Clamp(2)), ["one", "世界…"]);
    assert_eq!(lines("one\n\nnext", 4, Clamp(2)), ["one", "…"]);
    assert_eq!(lines("ab\n", 3, Clamp(1)), ["ab…"]);
    assert_eq!(lines("a    ", 2, Clamp(1)), ["a"]);
    assert_eq!(lines("abc", 1, Clamp(1)), ["…"]);
    assert_eq!(lines("abc", 0, Clamp(1)), [""]);
}

#[test]
fn clamp_measures_the_shaped_suffix_and_skips_hidden_lines() {
    let label = Label::new("abc\nsecret", Alignment::Start);
    let result = label.lines(4., TextFlow::Clamp(1), |s| match s {
        "abc…" => Ok(5.),
        s if s.contains('s') => Err("hidden line"),
        _ => Ok(s.chars().count() as f32),
    });
    assert_eq!(result.unwrap(), ["ab…"]);
    assert_eq!(
        label.lines(4., TextFlow::Clamp(1), |s| match s.ends_with('…') {
            true => Err("suffix"),
            false => Ok(1.),
        }),
        Err("suffix")
    );
    assert_eq!(
        label.lines(4., TextFlow::Wrap, |_| Err("measure")),
        Err("measure")
    );
    assert!(
        label
            .lines(4., TextFlow::Clamp(0), |_| Err("unreachable"))
            .unwrap()
            .is_empty()
    );
}
