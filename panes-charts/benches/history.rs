use panes::Rect;
use panes_charts::{Chart, ChartError, DefaultLabels, Domain, History, Kind, Sample, Series};
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, StatsAlloc};
use std::{
    alloc::System,
    hint::black_box,
    io::{self, Write},
    time::Instant,
};

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error(transparent)]
    Chart(#[from] ChartError),
    #[error(transparent)]
    Output(#[from] io::Error),
}
fn main() -> Result<(), Failure> {
    for size in [4096, 65536, 262144] {
        for width in [160, 640, 1280] {
            run(size, width)?;
        }
    }
    Ok(())
}
fn run(size: usize, width: usize) -> Result<(), Failure> {
    let mut ring = History::new(size)?;
    let sample = |i: usize| match i % 4096 {
        0 => Sample::gap(i as f64),
        _ => Sample::new(i as f64, ((i as f64) * 0.002).sin()),
    };
    for i in 0..size {
        ring.push(sample(i))?;
    }
    let update = Region::new(ALLOCATOR);
    let now = Instant::now();
    for i in size..size + 10000 {
        ring.push(sample(i))?;
    }
    let elapsed = now.elapsed() / 10000;
    let writes = update.change();
    assert_eq!(writes.allocations, 0);
    let range = Domain::new(10000., (size + 9999) as f64)?;
    let rect = Rect {
        x: 0.,
        y: 0.,
        w: width as f32,
        h: 180.,
    };
    let frame = Region::new(ALLOCATOR);
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..50 {
        let data = ring.visible(range, width);
        count = data.len();
        let rows = [Series::new(1, "Load", &data)];
        let scene = Chart::new("Trend", Kind::Line, &rows).resolve(rect, &DefaultLabels)?;
        black_box(scene);
    }
    let frame_time = start.elapsed() / 50;
    let draw = frame.change();
    assert!(count <= 7 * width);
    writeln!(
        io::stdout(),
        "history {size} width {width} retained {} B append {elapsed:?} frame {frame_time:?} alloc/frame {} realloc/frame {} points {count}",
        ring.retained_bytes(),
        draw.allocations / 50,
        draw.reallocations / 50
    )?;
    Ok(())
}
