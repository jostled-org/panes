#[path = "shared/canvas.rs"]
pub mod canvas;
#[path = "shared/dashboard.rs"]
pub mod dashboard;
#[path = "gallery/preview.rs"]
pub mod preview;
use panes_widgets::{Input, Typeface};
use thiserror::Error;

#[derive(Debug, Error)]
enum Failure {
    #[error(transparent)]
    Frame(#[from] preview::Failure),
    #[error(transparent)]
    Model(#[from] dashboard::Failure),
}

fn main() -> Result<(), Failure> {
    let mut board = dashboard::Dashboard::new()?;
    board.filter("north")?;
    board.send(Input::Next)?;
    save(&board, "filtered.ppm")?;
    board.send(Input::Activate)?;
    board.update()?;
    save(&board, "details.ppm")?;
    board.send(Input::Escape)?;
    save(&board, "restored.ppm")
}

fn save(board: &dashboard::Dashboard, path: &str) -> Result<(), Failure> {
    let frame = preview::render_with(|canvas| {
        canvas.set_size(640, 240, 1.);
        canvas.clear_rect(
            0,
            0,
            640,
            240,
            palette_core::femtovg::to_color(&panes_widgets::Skin::dark().background),
        );
        let face = Typeface::from_bytes(
            canvas,
            include_bytes!("../tests/fonts/lexend.ttf"),
            board.scale,
        )?;
        canvas::draw(canvas, board, face)?;
        Ok(())
    })?;
    Ok(preview::write_ppm(path, &frame)?)
}
