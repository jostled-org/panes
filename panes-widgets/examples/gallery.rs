#[path = "gallery/preview.rs"]
mod preview;

use preview::{Failure, Theme, render};
use std::io::{Error, ErrorKind};

fn main() -> Result<(), Failure> {
    let mut args = std::env::args().skip(1);
    let usage = || {
        Error::new(
            ErrorKind::InvalidInput,
            "usage: gallery FONT TIME [dark|light]",
        )
    };
    let font = args.next().ok_or_else(usage)?;
    let time = args.next().ok_or_else(usage)?;
    let theme = match args.next().as_deref() {
        None | Some("dark") => Theme::Dark,
        Some("light") => Theme::Light,
        Some(_) => return Err(usage().into()),
    };
    let frame = render(&font, &time, theme)?;
    preview::write_ppm("gallery.ppm", &frame)
}
