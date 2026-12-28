#[cfg(feature = "egui")]
#[path = "shared/context.rs"]
mod context;
#[path = "shared/gallery.rs"]
pub mod gallery;
#[path = "shared/mixed.rs"]
pub mod mixed;
#[path = "shared/preview.rs"]
pub mod preview;
use panes_charts::Item;
use panes_widgets::{Skin, Typeface};
use std::io::{self, Write};
use thiserror::Error;

#[derive(Debug, Error)]
enum Failure {
    #[error(transparent)]
    Model(#[from] mixed::Failure),
    #[error(transparent)]
    Preview(#[from] preview::Failure),
    #[error(transparent)]
    Layout(#[from] panes::PaneError),
    #[error(transparent)]
    Output(#[from] io::Error),
}
fn main() -> Result<(), Failure> {
    let app = gallery::Dashboard {
        selected: Some(Item::Sample(1, 0.)),
        ..Default::default()
    };
    let ctx = context::context();
    for i in 0..10 {
        let board = mixed::Mixed::new(&app, 640., 240., i)?;
        canvas(&board, i)?;
        immediate(&board, &ctx)?;
        terminal(&board)?;
    }
    Ok(())
}
fn canvas(board: &mixed::Mixed, index: usize) -> Result<(), Failure> {
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        let bytes = include_bytes!("shared/lexend.ttf");
        let face = Typeface::from_bytes(canvas, bytes, 1.)?;
        let font = canvas.add_font_mem(bytes)?;
        let layout = panes_femtovg::resolve_layout(&board.layout, 640., 240.)?;
        panes_widgets::render_canvas(&layout, canvas, face, &Skin::dark(), |id| board.widget(id))?;
        board.scene.draw(canvas, font)?;
        Ok(())
    })?;
    preview::write_ppm(&format!("chart-{:02}.ppm", index + 1), &frame)?;
    Ok(())
}
fn immediate(board: &mixed::Mixed, ctx: &egui::Context) -> Result<(), Failure> {
    let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640., 240.));
    let layout = panes_egui::resolve_layout(&board.layout, area)?;
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(area),
            ..Default::default()
        },
        |ui| {
            panes_widgets::render_egui(&layout, ui, |id| board.widget(id));
            board.scene.paint(ui.painter());
        },
    );
    out.textures_delta.clear();
    writeln!(
        io::stdout(),
        "{} · {} egui shapes",
        board.scene.title,
        out.shapes.len()
    )?;
    Ok(())
}
fn terminal(board: &mixed::Mixed) -> Result<(), Failure> {
    use ratatui::{buffer::Buffer, layout::Rect};
    let area = Rect::new(0, 0, 108, 14);
    let frame = panes_ratatui::resolve_layout(&board.layout, area)?;
    let mut buf = Buffer::empty(area);
    panes_widgets::render_terminal(&frame, &mut buf, |id| board.widget(id));
    board.scene.terminal(
        frame.get(board.chart_id).ok_or(mixed::Failure::Panel)?,
        &mut buf,
    );
    for row in buf.content.chunks(108) {
        writeln!(
            io::stdout(),
            "{}",
            row.iter().map(|cell| cell.symbol()).collect::<String>()
        )?;
    }
    Ok(())
}
