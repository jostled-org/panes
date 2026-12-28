use panes::Rect;
use panes_widgets::*;

const AREA: Rect = Rect {
    x: 10.,
    y: 20.,
    w: 300.,
    h: 80.,
};
const THEME: Item = Item::new(7, "Color theme")
    .with_value("Ember")
    .with_tone(Tone::Warning);

#[test]
fn a_value_shares_the_row_target_and_keeps_its_own_semantics() {
    let items = [THEME, Item::new(2, "Reset")];
    let list = Choices::new(ChoiceMode::Sidebar, &items, Some(7)).unwrap();
    let node = list.node(7, AREA).unwrap();
    assert_eq!((node.name, node.value()), ("Color theme", Some("Ember")));
    assert!(node.selected);
    assert_eq!(THEME.node(AREA, Kind::Password).value(), None);
    let widget = Widget::choices(9, "Settings", &list);
    assert_eq!(widget.parts().count(), 2);
    let mut rows = widget.layout(AREA);
    let (bounds, first) = rows.next().unwrap();
    assert_eq!(bounds.w, AREA.w);
    assert_eq!(first.value.as_deref(), Some("Ember"));
    assert_eq!(first.tone, Tone::Warning);
    for x in [11., 309.] {
        assert_eq!(
            widget.input(AREA, Input::Pointer(x, 25.)),
            Some(Intent::Choose(7))
        );
    }
    let (_, plain) = rows.next().unwrap();
    assert_eq!((plain.value.as_deref(), plain.tone), (None, Tone::Neutral));
}

#[test]
fn menu_keeps_values_and_disabled_tones() {
    let opener = Node::new(99, AREA, "Options", Kind::Button);
    let items = [
        THEME,
        Item {
            enabled: false,
            ..Item::new(8, "Remove").with_tone(Tone::Error)
        },
    ];
    let menu = ContextMenu::open(10, AREA, opener, None, &items, &mut Focus::default()).unwrap();
    assert_eq!(menu.entries()[0].value(), Some("Ember"));
    let view = Widget::menu(10, "Actions", &menu);
    let mut rows = view.parts();
    let theme = rows.next().unwrap();
    assert_eq!(
        (theme.value.as_deref(), theme.tone),
        (Some("Ember"), Tone::Warning)
    );
    assert_eq!(rows.next().unwrap().tone, Tone::Error);
    assert_eq!(view.action(1), None);
}

#[cfg(feature = "ratatui")]
#[test]
fn terminal_shares_spare_columns_and_ellipsizes_both_sides() {
    use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget as Draw};
    let items = [
        Item::new(1, "ABCDEFGHI")
            .with_value("123456789")
            .with_tone(Tone::Error),
        Item::new(2, "ABCDEFGHI").with_value("1"),
        Item::new(3, "界").with_value("12345678"),
    ];
    let list = Choices::new(ChoiceMode::Sidebar, &items, Some(1)).unwrap();
    let view = Widget::choices(9, "Settings", &list);
    let area = Rect::new(2, 3, 11, 3);
    let mut buffer = Buffer::empty(area);
    (&view).render(area, &mut buffer);
    let line = |y: u16| (2..13).map(|x| buffer[(x, y)].symbol()).collect::<String>();
    assert_eq!(line(3), "ABCDE… 123…");
    assert_eq!(line(4), "ABCDEFGHI 1");
    assert!(line(5).ends_with(" 12345678"));
    assert_eq!(buffer[(12, 3)].fg, Color::LightRed);
}

#[cfg(any(feature = "css", feature = "wasm"))]
#[test]
fn web_values_are_escaped_and_separate_from_the_name() {
    let items = [Item::new(1, "A & B").with_value("<red>\"")];
    for mode in [ChoiceMode::Sidebar, ChoiceMode::Radio, ChoiceMode::Tabs] {
        let list = Choices::new(mode, &items, None).unwrap();
        let html = Widget::choices(9, "Settings", &list).html();
        assert_eq!(html.matches("data-part=").count(), 1);
        assert!(html.contains("aria-label=\"A &amp; B\""));
        assert!(html.contains("aria-description=\"&lt;red&gt;&quot;\""));
        assert!(html.contains(">&lt;red&gt;&quot;</span>"));
        assert!(!html.contains("<red>"));
    }
}
