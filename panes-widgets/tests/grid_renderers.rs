use panes::Rect;
use panes_widgets::*;

const BIG: Key = 9_007_199_254_740_993;
const ACTIVE: CellKey = CellKey {
    row: BIG,
    column: u64::MAX,
};

fn model() -> Result<VirtualGrid, VirtualGridError> {
    let mut grid = VirtualGrid::new(
        &[BIG, 2, 3],
        &[u64::MAX, 2, 3],
        GridLayout {
            bounds: Rect {
                x: 5.,
                y: 3.,
                w: 24.,
                h: 6.,
            },
            row_height: 2.,
            column_width: 8.,
            row_header_width: 8.,
            column_header_height: 2.,
        },
    )?;
    grid.set_focus(Some(ACTIVE))?;
    grid.select(Some(ACTIVE))?;
    Ok(grid)
}
fn snapshot(grid: &VirtualGrid) -> GridFrame {
    let mut calls = 0;
    let frame = grid.view().frame(17, "<grid>", |hit| {
        calls += 1;
        match hit {
            GridHit::RowHeader(_) => Some(GridLabel::new("row")),
            GridHit::ColumnHeader(_) => Some(GridLabel::new("col")),
            GridHit::Cell(ACTIVE) => Some(GridLabel {
                text: "<X>".into(),
                accessible_name: Some("A & B".into()),
                tone: Tone::Success,
            }),
            _ => None,
        }
    });
    assert_eq!(calls, 8);
    frame
}

#[test]
fn events_keep_instance_and_pair_across_refresh() {
    let mut grid = model().unwrap();
    let event = GridEvent {
        key: 17,
        action: GridAction::Activate(ACTIVE),
    };
    let old = snapshot(&grid);
    assert_eq!(old.input(Input::Activate), Some(event));
    assert_eq!(old.input(Input::Touch(13., 5.)), Some(event));
    assert_eq!(old.input(Input::Pointer(5., 5.)), None);
    assert_eq!(
        grid.refresh(&[2, BIG, 3], &[2, u64::MAX, 3]).unwrap(),
        GridLoss::default()
    );
    grid.scroll_to(0, 0);
    let new = snapshot(&grid);
    assert_eq!(new.input(Input::Activate), Some(event));
    assert_eq!(new.input(Input::Pointer(21., 7.)), Some(event));
    grid.set_focus(None).unwrap();
    assert_eq!(grid.apply(event.action), Some(ACTIVE));
    assert_eq!(grid.focused(), Some(ACTIVE));
    grid.scroll_to(0, 0);
    assert!(grid.refresh(&[2, 3], &[2, 3]).unwrap().focus.is_some());
    assert_eq!(grid.apply(event.action), None);
    assert_eq!(grid.focused(), None);
}

#[cfg(feature = "ratatui")]
#[test]
fn terminal_pins_and_clips_at_absolute_bounds() {
    use ratatui::{buffer::Buffer, layout::Rect as Area, widgets::Widget as Draw};
    let frame = snapshot(&model().unwrap());
    let mut buffer = Buffer::empty(Area::new(4, 2, 28, 9));
    frame
        .terminal(TerminalStyle::default())
        .render(Area::new(5, 3, 24, 6), &mut buffer);
    for (column, row, text) in [
        (5, 5, "r"),
        (13, 3, "c"),
        (13, 5, "<"),
        (29, 5, " "),
        (13, 9, " "),
    ] {
        assert_eq!(buffer[(column, row)].symbol(), text);
    }
    assert_eq!(
        frame.input(Input::Pointer(13., 5.)).unwrap().action,
        GridAction::Activate(ACTIVE)
    );
}
#[cfg(feature = "femtovg")]
#[test]
fn canvas_restores_transform() {
    let mut canvas = femtovg::Canvas::new(femtovg::renderer::Void).unwrap();
    canvas.set_size(640, 480, 1.);
    canvas.translate(7., 11.);
    let before = canvas.transform();
    let face = Typeface::from_bytes(&mut canvas, include_bytes!("fonts/lexend.ttf"), 1.).unwrap();
    snapshot(&model().unwrap())
        .draw(&mut canvas, face, &Skin::dark(), 12.)
        .unwrap();
    assert_eq!(canvas.transform(), before);
    canvas.flush_to_output(());
}
#[cfg(feature = "egui")]
#[test]
fn egui_paints_clipped_cells_in_two_panes() {
    let context = egui::Context::default();
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "Lexend".into(),
        egui::FontData::from_static(include_bytes!("fonts/lexend.ttf")).into(),
    );
    fonts
        .families
        .insert(egui::FontFamily::Proportional, vec!["Lexend".into()]);
    context.set_fonts(fonts);
    let a = snapshot(&model().unwrap());
    let mut b = snapshot(&model().unwrap());
    b.key = 18;
    let mut output = context.run_ui(egui::RawInput::default(), |ui| {
        assert_eq!(a.show_egui(ui), None);
        assert_eq!(b.show_egui(ui), None);
    });
    output.textures_delta.clear();
    assert!(
        output
            .shapes
            .iter()
            .any(|s| s.clip_rect.width() == 8. && s.clip_rect.height() == 2.)
    );
    assert_ne!(a.input(Input::Activate), b.input(Input::Activate));
}
#[cfg(any(feature = "css", feature = "wasm"))]
#[test]
fn web_has_local_geometry_global_indices_and_exact_ids() {
    let mut grid = model().unwrap();
    let html = snapshot(&grid).html();
    assert!(html.contains("aria-label=\"&lt;grid&gt;\""));
    assert!(html.contains("aria-label=\"A &amp; B\""));
    assert!(html.contains("&lt;X&gt;"));
    assert!(html.contains("aria-rowcount=\"4\""));
    assert!(html.contains("aria-colcount=\"4\""));
    assert!(html.contains("aria-activedescendant=\"vg-17-9007199254740993-18446744073709551615\""));
    assert!(html.contains("left:8px;top:2px"));
    assert_eq!(html.matches("role=\"gridcell\"").count(), 4);
    grid.scroll_to(1, 1);
    let other = snapshot(&grid).html();
    assert!(!other.contains("aria-activedescendant"));
    assert!(other.contains("aria-rowindex=\"4\""));
    assert!(other.contains("aria-colindex=\"4\""));
    assert!(WIDGET_JS.contains("export function bindVirtualGrid"));
}

#[cfg(feature = "egui")]
#[test]
fn egui_routes_arrows_and_activation_to_the_clicked_pane() {
    use egui::{Event, Modifiers, PointerButton, RawInput};
    let ctx = egui::Context::default();
    let mut left = model().unwrap();
    let mut right = model().unwrap();
    right
        .set_layout(GridLayout {
            bounds: Rect {
                x: 60.,
                ..right.layout().bounds
            },
            ..right.layout()
        })
        .unwrap();
    let mut other = snapshot(&right);
    other.key = 18;
    let pos = egui::pos2(15., 6.);
    let click = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let press = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let mut actions = Vec::new();
    for events in [
        vec![],
        vec![Event::PointerMoved(pos), click(true)],
        vec![click(false)],
        vec![],
        vec![press(egui::Key::ArrowRight)],
        vec![press(egui::Key::Enter)],
    ] {
        let frame = snapshot(&left);
        let mut output = ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                if let Some(event) = frame.show_egui(ui) {
                    actions.push(event.action);
                    left.apply(event.action);
                }
                assert_eq!(other.show_egui(ui), None);
            },
        );
        output.textures_delta.clear();
    }
    assert_eq!(
        actions,
        [
            GridAction::Activate(ACTIVE),
            GridAction::Navigate(Motion::Step(Direction::Right)),
            GridAction::Activate(CellKey {
                row: BIG,
                column: 2
            })
        ]
    );
}
