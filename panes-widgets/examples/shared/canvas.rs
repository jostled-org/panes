use crate::dashboard::Dashboard;
use femtovg::{Align, Canvas, Color, ErrorKind, Paint, Renderer};
use palette_core::femtovg::solid_paint;
use panes_widgets::{Kind, Skin, Tone, Typeface, surface};

pub fn draw(
    canvas: &mut Canvas<impl Renderer>,
    board: &Dashboard,
    face: Typeface,
) -> Result<(), ErrorKind> {
    paint(canvas, board, face, &Skin::dark())
}

pub fn paint(
    canvas: &mut Canvas<impl Renderer>,
    board: &Dashboard,
    face: Typeface,
    skin: &Skin,
) -> Result<(), ErrorKind> {
    for node in board.nodes().iter().filter(|n| n.layer.is_none()) {
        let mut row = *node;
        if row.kind == Kind::TextBox && !board.query.is_empty() {
            row = row.with_value(&board.query);
        }
        skin.control(canvas, face, row, board.current(), Tone::Neutral)?;
    }
    if board.rows().is_empty() {
        let empty = panes::Rect {
            y: board.view.h * 0.5,
            h: board.view.h * 0.5,
            ..board.view
        };
        face.label(
            canvas,
            empty,
            panes_widgets::EmptyState::no_matches(None).message,
            16.,
            Align::Center,
            &skin.muted,
        )?;
    }
    if board.active().is_some() {
        details(canvas, board, face, skin)?;
    }
    Ok(())
}

fn details(
    canvas: &mut Canvas<impl Renderer>,
    board: &Dashboard,
    face: Typeface,
    skin: &Skin,
) -> Result<(), ErrorKind> {
    let dialog = board.dialog();
    surface(
        canvas,
        board.view,
        0.,
        &Paint::color(Color::rgba(0, 4, 10, 175)),
    );
    surface(canvas, dialog, 14., &solid_paint(&skin.background));
    let title = panes::Rect {
        x: dialog.x + 12.,
        y: dialog.y + dialog.h * 0.04,
        w: (dialog.w - 24.).max(0.),
        h: dialog.h * 0.13,
    };
    if let Some(row) = board.selected_station() {
        let heading = format!("{} · Round-trip latency", row.cells[0]);
        face.label(canvas, title, &heading, 14., Align::Center, &skin.muted)?;
    }
    let reading = panes::Rect {
        y: title.y + title.h,
        h: dialog.h * 0.18,
        ..title
    };
    face.with_weight(600.).with_tabular_digits().label(
        canvas,
        reading,
        &board.metric(),
        25.,
        Align::Center,
        &skin.text,
    )?;
    for node in board.nodes().iter().filter(|n| n.layer.is_some()) {
        skin.control(canvas, face, *node, board.current(), Tone::Accent)?;
    }
    Ok(())
}
