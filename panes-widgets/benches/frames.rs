//! Time scroll or append through FemtoVG command generation, excluding GPU submission.
use femtovg::{Align, Canvas, renderer::Void};
use panes::Rect;
use panes_widgets::{ControlError, Grid, LogViewer, Row, Skin, Typeface};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::{
    alloc::System,
    io::{self, Write},
    time::Instant,
};
use thiserror::Error;

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

const FRAMES: usize = 1_000;
const ROWS: usize = 100_000;
const HEIGHT: usize = 24;
const WIDTH: u32 = 1280;

#[derive(Debug, Error)]
enum Failure {
    #[error(transparent)]
    Control(#[from] ControlError),
    #[error(transparent)]
    Output(#[from] io::Error),
    #[error(transparent)]
    Canvas(#[from] femtovg::ErrorKind),
    #[error("rendered {0} rows, expected {1}")]
    Count(usize, usize),
}

struct View {
    canvas: Canvas<Void>,
    face: Typeface,
    skin: Skin,
    rows: usize,
}

impl View {
    fn new(height: usize) -> Result<Self, Failure> {
        let mut canvas = Canvas::new(Void)?;
        canvas.set_size(WIDTH, height as u32, 1.);
        let face =
            Typeface::from_bytes(&mut canvas, include_bytes!("../tests/fonts/lexend.ttf"), 1.)?;
        Ok(Self {
            canvas,
            face,
            skin: Skin::dark(),
            rows: 0,
        })
    }
    fn row(&mut self, cells: &[&str], widths: &[f32]) -> Result<(), Failure> {
        let mut bounds = Rect {
            x: 0.,
            y: (self.rows * HEIGHT) as f32,
            w: 0.,
            h: HEIGHT as f32,
        };
        for (&cell, &width) in cells.iter().zip(widths) {
            bounds.w = width;
            self.face.label(
                &mut self.canvas,
                bounds,
                cell,
                15.,
                Align::Left,
                &self.skin.text,
            )?;
            bounds.x += width;
        }
        self.rows += 1;
        Ok(())
    }
}

fn measure(
    name: &str,
    height: usize,
    mut draw: impl FnMut(&mut View, usize) -> Result<(), Failure>,
) -> Result<(), Failure> {
    let expected = height.div_ceil(HEIGHT);
    let mut view = View::new(height)?;
    let mut render = |frame| {
        view.rows = 0;
        draw(&mut view, frame)?;
        view.canvas.flush_to_output(());
        match view.rows == expected {
            true => Ok(()),
            false => Err(Failure::Count(view.rows, expected)),
        }
    };
    for frame in 0..128 {
        render(frame)?;
    }
    let region = Region::new(ALLOCATOR);
    let start = Instant::now();
    for frame in 0..FRAMES {
        render(frame)?;
    }
    let elapsed = start.elapsed().as_secs_f64() * 1e6 / FRAMES as f64;
    let stats = region.change();
    writeln!(
        io::stdout(),
        "{name},{WIDTH}x{height},{FRAMES},{expected},{},{},{elapsed:.1}",
        stats.allocations,
        stats.reallocations
    )?;
    Ok(())
}

fn main() -> Result<(), Failure> {
    let source: Vec<_> = (0..ROWS)
        .map(|key| Row::new(key as u64, &["North", "Healthy", "24 ms"]))
        .collect();
    let mut grid = Grid::new(&source, &[600., 400., 280.])?;
    let mut log = LogViewer::new(4096)?;
    for _ in 0..4096 {
        log.push("Connected to the north relay");
    }
    writeln!(
        io::stdout(),
        "view,viewport,frames,rows_per_frame,allocations,reallocations,mean_us"
    )?;
    for height in [720, 1080] {
        measure("grid", height, |view, frame| {
            grid.scroll(frame * 37 % ROWS, height as f32, HEIGHT as f32);
            for row in grid.window() {
                view.row(row.cells, grid.widths())?;
            }
            Ok(())
        })?;
        measure("log", height, |view, _| {
            log.push("Connected to the east relay");
            for (_, line) in log.window(height / HEIGHT) {
                view.row(&[line], &[WIDTH as f32])?;
            }
            Ok(())
        })?;
    }
    Ok(())
}
