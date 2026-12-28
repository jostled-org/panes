#[path = "shared/catalog.rs"]
mod catalog;

use std::io::{self, Write};

fn main() -> io::Result<()> {
    let before = catalog::samples(false).map_err(io::Error::other)?;
    let after = catalog::samples(true).map_err(io::Error::other)?;
    let mut out = io::stdout().lock();
    for (index, (first, next)) in before.iter().zip(after.iter()).enumerate() {
        writeln!(
            out,
            "{:02}  {:24} {} → {}",
            index + 1,
            first.name,
            first.value,
            next.value
        )?;
    }
    Ok(())
}
