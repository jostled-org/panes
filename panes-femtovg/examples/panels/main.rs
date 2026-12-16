#[path = "../../tests/support/offscreen.rs"]
mod offscreen;
mod scene;

use std::io::{self, BufWriter, Write};

use offscreen::{HEIGHT, Offscreen, RenderError, WIDTH};
use thiserror::Error;

#[derive(Debug, Error)]
enum ExampleError {
    #[error(transparent)]
    Render(#[from] RenderError),
    #[error(transparent)]
    Layout(#[from] panes::PaneError),
    #[error("writing the PPM image failed: {0}")]
    Output(#[from] io::Error),
}

fn main() -> Result<(), ExampleError> {
    let mut target = Offscreen::new()?;
    scene::draw(&mut target.canvas)?;
    write_ppm(&target.read()?)?;
    Ok(())
}

fn write_ppm(pixels: &[u8]) -> io::Result<()> {
    let mut output = BufWriter::new(io::stdout().lock());
    writeln!(output, "P6\n{WIDTH} {HEIGHT}\n255")?;
    for pixel in pixels.as_chunks::<4>().0 {
        output.write_all(&pixel[..3])?;
    }
    output.flush()
}
