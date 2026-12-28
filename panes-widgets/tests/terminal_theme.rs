#![cfg(feature = "ratatui")]

use palette_core::{Color as Rgb, Palette};
use panes_widgets::{
    Badge, ChoiceMode, Choices, Item, State, TerminalStyle, Tone, Widget, render_terminal,
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier},
    widgets::Widget as Draw,
};

fn palette() -> Palette {
    let mut palette = Palette::default();
    let slot = |r| Some(Rgb { r, g: 10, b: 20 });
    palette.base.background = slot(1);
    palette.base.foreground = slot(2);
    palette.base.foreground_dark = slot(3);
    palette.semantic.info = slot(4);
    palette.semantic.success = slot(5);
    palette.semantic.warning = slot(6);
    palette.semantic.error = slot(7);
    palette.surface.focus = slot(8);
    palette.surface.selection = slot(9);
    palette.typography.selection_text = slot(10);
    palette
}

fn color(slot: u8) -> Color {
    Color::Rgb(slot, 10, 20)
}

#[test]
fn a_palette_colors_the_whole_control_and_preserves_state_precedence() {
    let style = TerminalStyle::from(&palette().resolve());
    let area = Rect::new(3, 2, 15, 1);
    let mut buffer = Buffer::empty(Rect::new(0, 0, 22, 5));
    for (tone, state, slot) in [
        (Tone::Neutral, State::Ready, 2),
        (Tone::Accent, State::Ready, 4),
        (Tone::Success, State::Ready, 5),
        (Tone::Warning, State::Ready, 6),
        (Tone::Error, State::Ready, 7),
        (Tone::Success, State::Invalid, 7),
        (Tone::Error, State::Busy, 3),
        (Tone::Warning, State::Disabled, 3),
    ] {
        let view = Widget::badge(
            1,
            &Badge {
                tone,
                text: "Ready",
            },
        )
        .state(state);
        style.widget(&view).render(area, &mut buffer);
        assert_eq!(buffer[(5, 2)].fg, color(slot));
        assert!(buffer[(5, 2)].modifier.contains(Modifier::BOLD));
        assert_eq!(buffer[(17, 2)].bg, color(1));
    }
    assert_eq!(buffer[(2, 2)].bg, Color::Reset);
    assert_eq!(buffer[(18, 2)].bg, Color::Reset);
}

#[test]
fn selected_focused_and_disabled_rows_cover_names_gaps_and_values() {
    let items = [
        Item::new(1, "Theme").with_value("Ember"),
        Item::new(2, "Save")
            .with_value("Off")
            .with_tone(Tone::Warning),
        Item {
            enabled: false,
            ..Item::new(3, "Locked")
                .with_value("Yes")
                .with_tone(Tone::Error)
        },
    ];
    let list = Choices::new(ChoiceMode::Sidebar, &items, Some(1)).unwrap();
    let view = Widget::choices(9, "Settings", &list).focus_part(1);
    let area = Rect::new(0, 0, 20, 3);
    let mut buffer = Buffer::empty(area);
    let layout = panes::Layout::row(["settings"]).unwrap();
    let frame = panes_ratatui::resolve_layout(&layout, area).unwrap();
    let style = TerminalStyle::from(&palette());
    style.render(&frame, &mut buffer, |_| Some(&view));
    for x in [0, 10, 19] {
        assert_eq!(
            (buffer[(x, 0)].fg, buffer[(x, 0)].bg),
            (color(10), color(9))
        );
        assert_eq!((buffer[(x, 1)].fg, buffer[(x, 1)].bg), (color(6), color(8)));
        assert_eq!((buffer[(x, 2)].fg, buffer[(x, 2)].bg), (color(3), color(1)));
    }
    assert!(buffer[(0, 0)].modifier.contains(Modifier::UNDERLINED));
    assert_eq!(buffer[(0, 1)].modifier, Modifier::BOLD);
    assert_eq!(buffer[(19, 0)].symbol(), "r");
    let mut single = Buffer::empty(area);
    style.widget(&view).render(area, &mut single);
    assert_eq!(buffer, single);
}

#[test]
fn an_empty_control_clears_to_the_theme_without_touching_unmapped_panels() {
    let area = Rect::new(0, 0, 20, 2);
    let layout = panes::Layout::row(["empty", "other"]).unwrap();
    let frame = panes_ratatui::resolve_layout(&layout, area).unwrap();
    let first = frame.panels().find(|p| p.kind == "empty").unwrap().id;
    let view = Widget::multi_select(1, "Empty", &[], &Default::default());
    let mut buffer = Buffer::empty(area);
    buffer[(0, 0)].set_symbol("x");
    buffer[(19, 0)].set_symbol("y");
    TerminalStyle::from(&palette())
        .render(&frame, &mut buffer, |id| (id == first).then_some(&view));
    assert_eq!(buffer[(0, 0)].symbol(), " ");
    assert_eq!(buffer[(9, 1)].bg, color(1));
    assert_eq!(buffer[(10, 1)].bg, Color::Reset);
    assert_eq!(buffer[(19, 0)].symbol(), "y");
}

#[test]
fn changing_the_theme_does_not_modify_the_widget_or_the_default_renderer() {
    let area = Rect::new(0, 0, 18, 1);
    let layout = panes::Layout::row(["sample"]).unwrap();
    let frame = panes_ratatui::resolve_layout(&layout, area).unwrap();
    let view = Widget::button(7, "Apply").focused(true);
    let mut buffer = Buffer::empty(area);
    for preset in ["catppuccin", "tokyonight"] {
        let theme = palette_core::load_preset(preset).unwrap().resolve();
        TerminalStyle::from(&theme)
            .widget(&view)
            .render(area, &mut buffer);
        let Rgb { r, g, b } = theme.surface.focus;
        assert_eq!(buffer[(0, 0)].bg, Color::Rgb(r, g, b));
        assert_eq!(buffer[(0, 0)].modifier, Modifier::BOLD);
    }
    render_terminal(&frame, &mut buffer, |_| Some(&view));
    assert_eq!(buffer[(9, 0)].bg, Color::Reset);
    assert_eq!(buffer[(9, 0)].fg, Color::Reset);
    assert_eq!(buffer[(9, 0)].modifier, Modifier::BOLD | Modifier::REVERSED);
    let mut plain = Buffer::empty(area);
    (&view).render(area, &mut plain);
    assert_eq!(plain, buffer);
}
