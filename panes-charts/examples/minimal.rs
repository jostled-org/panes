use panes::Rect;
use panes_charts::{Chart, ChartError, DefaultLabels, Input, Inspection, Kind, Sample, Series};
use std::io::{self, Write};

#[derive(Debug, thiserror::Error)]
enum Failure {
    #[error(transparent)]
    Chart(#[from] ChartError),
    #[error(transparent)]
    Output(#[from] io::Error),
}

fn main() -> Result<(), Failure> {
    let base = 1_u64 << 53;
    let samples = [
        Sample::bytes(0., base),
        Sample::bytes(1., base + 1),
        Sample::gap(2.),
        Sample::bytes(3., base + 4),
    ];
    let series = [Series::new(1, "Archive", &samples)];
    let mut chart = Chart::new("Capacity", Kind::Line, &series);
    chart.unit = "B";
    chart.byte_origin = base;
    let scene = chart.resolve(
        Rect {
            x: 15.,
            y: 20.,
            w: 520.,
            h: 180.,
        },
        &DefaultLabels,
    )?;
    let mut out = io::stdout().lock();
    writeln!(out, "{}", scene.summary)?;
    let mut inspection = Inspection::default();
    for _ in &scene.targets {
        if let Some(t) = inspection.route(&scene, Input::Next) {
            writeln!(out, "{} at {:?}", t.description, t.anchor)?;
        }
    }
    #[cfg(any(feature = "css", feature = "wasm"))]
    std::fs::write("capacity.svg", scene.svg())?;
    Ok(())
}
