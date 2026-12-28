#[path = "shared/catalog.rs"]
mod catalog;
#[cfg(feature = "ratatui")]
#[path = "shared/widgets.rs"]
pub mod widgets;

use std::io::{self, Write};

fn main() -> io::Result<()> {
    let before = catalog::samples(false).map_err(io::Error::other)?;
    let after = catalog::samples(true).map_err(io::Error::other)?;
    let mut out = io::stdout().lock();
    #[cfg(feature = "ratatui")]
    let controls = widgets::gallery().map_err(io::Error::other)?;
    for (index, (first, next)) in before.iter().zip(after.iter()).enumerate() {
        writeln!(
            out,
            "{:02}  {:24} {} → {}",
            index + 1,
            first.name,
            first.value,
            next.value
        )?;
        #[cfg(feature = "ratatui")]
        draw(&mut out, &controls[index])?;
    }
    Ok(())
}

#[cfg(feature = "ratatui")]
fn draw(out: &mut impl Write, view: &panes_widgets::Widget) -> io::Result<()> {
    use ratatui::{buffer::Buffer, layout::Rect};
    let layout = panes::Layout::row(["sample"]).map_err(io::Error::other)?;
    let height = match view.parts().next().map(|p| p.mark) {
        Some(panes_widgets::Mark::Multiline) => 3,
        _ => view.rows().len() as u16,
    };
    let area = Rect::new(0, 0, 56, height);
    let frame = panes_ratatui::resolve_layout(&layout, area).map_err(io::Error::other)?;
    let mut screen = Buffer::empty(area);
    panes_widgets::render_terminal(&frame, &mut screen, |_| Some(view));
    for row in screen.content.chunks(usize::from(area.width)) {
        let glyphs = row.iter().map(|cell| cell.symbol()).collect::<String>();
        writeln!(out, "    {}", glyphs.trim_end())?;
    }
    writeln!(out)
}
