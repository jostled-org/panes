#[path = "../examples/shared/widgets.rs"]
pub mod widgets;
use panes_widgets::*;

#[test]
fn gallery_has_39_distinct_renderable_controls() {
    let views = widgets::gallery().unwrap();
    assert_eq!(views.len(), 39);
    for (index, view) in views.iter().enumerate() {
        assert_eq!(view.key, index as u64 + 1);
        assert!(view.parts().next().is_some(), "{}", view.name);
    }
}
#[cfg(feature = "ratatui")]
#[test]
fn terminal_renders_every_control_inside_its_panel() {
    use ratatui::{buffer::Buffer, layout::Rect};
    let area = Rect::new(0, 0, 48, 6);
    let layout = panes::Layout::row(["control"]).unwrap();
    let frame = panes_ratatui::resolve_layout(&layout, area).unwrap();
    for view in widgets::gallery().unwrap() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 50, 8));
        render_terminal(&frame, &mut buffer, |_| Some(&view));
        let rendered = buffer
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(!rendered.trim().is_empty(), "{}", view.name);
        assert!(!rendered.contains("hidden-value"));
        assert_eq!(buffer[(48, 2)].symbol(), " ");
        match view.key {
            5 => assert!(rendered.contains("[x]")),
            27 => assert!(rendered.contains("●")),
            35 => assert!(rendered.contains("North") && rendered.contains("18")),
            _ => {}
        }
    }
}
#[cfg(feature = "css")]
#[test]
fn css_preserves_layout_and_escapes_untrusted_text() {
    let layout = panes::Layout::row(["a", "b"]).unwrap();
    let check = Widget::checkbox(44, "<hello> & \"world\"", Checkbox::Mixed);
    let (css, html) = render_css(&layout, |_| Some(&check));
    assert!(css.contains("[data-pane-root]"));
    assert!(html.contains("data-pane=\"a\""));
    assert!(html.contains("data-pane=\"b\""));
    assert!(html.contains("aria-checked=\"mixed\""));
    assert!(html.contains("&lt;hello&gt; &amp; &quot;world&quot;"));
    assert!(!html.contains("<hello>"));
}
#[cfg(any(feature = "css", feature = "wasm"))]
#[test]
fn web_controls_have_named_semantics_and_mask_passwords() {
    for view in widgets::gallery().unwrap() {
        let html = view.html();
        assert!(html.contains(&format!("data-widget=\"{}\"", view.key)));
        assert!(!html.contains("hidden-value"));
        match view.key {
            4 => assert!(html.contains("type=\"text\"")),
            6 => assert!(html.contains("role=\"switch\"")),
            19 => assert!(html.contains("<progress")),
            23 => assert!(html.contains("type=\"password\"")),
            27 => assert!(html.contains("type=\"range\"")),
            28 => assert!(html.contains("<textarea")),
            _ => {}
        }
    }
}
#[cfg(feature = "wasm")]
#[test]
fn wasm_positions_elements_from_resolved_rectangles() {
    let resolved = panes::Layout::row(["left", "right"])
        .unwrap()
        .resolve(500., 40.)
        .unwrap();
    let view = Widget::button(8, "Open");
    let html = render_wasm(&resolved, |_| Some(&view));
    assert!(html.contains("left:250px"));
    assert_eq!(html.matches("data-widget=").count(), 2);
}
#[cfg(feature = "femtovg")]
#[test]
fn canvas_draws_every_widget_at_a_nonzero_origin() {
    let mut canvas = femtovg::Canvas::new(femtovg::renderer::Void).unwrap();
    canvas.set_size(640, 240, 1.);
    let face = Typeface::from_bytes(&mut canvas, include_bytes!("fonts/lexend.ttf"), 1.).unwrap();
    let frame =
        panes_femtovg::resolve_layout(&panes::Layout::row(["blank", "test"]).unwrap(), 640., 240.)
            .unwrap();
    let id = frame.panels().find(|p| p.kind == "test").unwrap().id;
    for view in widgets::gallery().unwrap() {
        render_canvas(&frame, &mut canvas, face, &Skin::dark(), |panel| {
            (panel == id).then_some(&view)
        })
        .unwrap();
        canvas.flush_to_output(());
    }
}
#[cfg(feature = "egui")]
#[test]
fn egui_paints_every_widget_and_keeps_passwords_masked() {
    let ctx = egui::Context::default();
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "Lexend".into(),
        egui::FontData::from_static(include_bytes!("fonts/lexend.ttf")).into(),
    );
    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts.families.insert(family, vec!["Lexend".into()]);
    }
    ctx.set_fonts(fonts);
    let layout = panes::Layout::row(["sample"]).unwrap();
    let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(420., 192.));
    let frame = panes_egui::resolve_layout(&layout, area).unwrap();
    for view in widgets::gallery().unwrap() {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(area),
                ..Default::default()
            },
            |ui| {
                let events = render_egui(&frame, ui, |_| Some(&view));
                assert!(events.is_empty());
            },
        );
        output.textures_delta.clear();
        assert!(!output.shapes.is_empty(), "{}", view.name);
        assert!(!format!("{:?}", output.shapes).contains("hidden-value"));
        if matches!(view.key, 9 | 21) {
            assert!(output.shapes.iter().any(|shape| matches!(
                &shape.shape, egui::Shape::Text(text) if text.galley.text()=="32 ms" && text.pos.x>320.
            )));
        }
    }
}

#[test]
fn actions_rebuild_widgets_from_application_models() {
    let mut app = widgets::Showcase::new().unwrap();
    app.apply(5, Intent::Toggle, "").unwrap();
    app.apply(27, Intent::Set(45), "").unwrap();
    app.apply(17, Intent::Expand(8), "").unwrap();
    app.apply(16, Intent::Sort(1), "").unwrap();
    let views = app.views().unwrap();
    assert_eq!(views[4].node(panes::Rect::default()).value(), Some("false"));
    assert_eq!(views[26].node(panes::Rect::default()).value(), Some("45"));
    assert_eq!(views[16].rows().len(), 1);
    assert_eq!(views[15].rows().nth(2).unwrap()[0].text.as_ref(), "West");
}

#[cfg(feature = "egui")]
#[test]
fn egui_click_emits_one_keyed_toggle() {
    assert_eq!(
        click_actions(&Widget::checkbox(7, "Alerts", Checkbox::Checked), 9.),
        [(7, Intent::Toggle)]
    );
}

#[cfg(feature = "egui")]
#[test]
fn egui_value_click_chooses_the_row_once() {
    let items = [Item::new(7, "Theme").with_value("Ember")];
    let list = Choices::new(ChoiceMode::Sidebar, &items, None).unwrap();
    let view = Widget::choices(9, "Settings", &list);
    assert_eq!(click_actions(&view, 220.), [(9, Intent::Choose(7))]);
}

#[cfg(feature = "egui")]
fn click_actions(view: &Widget, x: f32) -> Vec<(Key, Intent)> {
    use egui::{Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
    let ctx = egui::Context::default();
    let area = Rect::from_min_size(pos2(0., 0.), vec2(240., 48.));
    let pos = pos2(x, 9.);
    let mut actions = Vec::new();
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    for events in [
        vec![],
        vec![Event::PointerMoved(pos), button(true)],
        vec![button(false)],
    ] {
        let mut frame = ctx.run_ui(
            RawInput {
                screen_rect: Some(area),
                events,
                ..Default::default()
            },
            |ui| {
                if let Some(event) = view.show_egui(ui, area) {
                    actions.push((event.key, event.intent));
                }
            },
        );
        frame.textures_delta.clear();
    }
    actions
}

#[cfg(feature = "egui")]
#[test]
fn egui_password_edit_preserves_existing_characters_without_painting_them() {
    use egui::{Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
    let ctx = egui::Context::default();
    let area = Rect::from_min_size(pos2(0., 0.), vec2(240., 48.));
    let view = Widget::editor(1, "Secret", &TextInput::password("history"));
    let pos = pos2(120., 15.);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let mut edited = None;
    for events in [
        vec![],
        vec![Event::PointerMoved(pos), button(true)],
        vec![button(false)],
        vec![Event::Text("!".into())],
    ] {
        let mut frame = ctx.run_ui(
            RawInput {
                screen_rect: Some(area),
                events,
                ..Default::default()
            },
            |ui| {
                if let Some(event) = view.show_egui(ui, area) {
                    edited = event.text;
                }
            },
        );
        frame.textures_delta.clear();
        assert!(!format!("{:?}", frame.shapes).contains("history"));
    }
    assert_eq!(edited.as_deref(), Some("history!"));
}
