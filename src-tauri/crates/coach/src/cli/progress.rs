//! `coach progress`: one more reading of how far the engine has come, from what `coach follow` found.

use std::path::Path;

use coach::progress::{add, summed};
use gamedata::{ProgressFile, ProgressReading, Verdict};

use super::load::{read, write};

fn show(reading: &ProgressReading) {
    let lanes = || reading.champions.values().flat_map(|lanes| lanes.values());
    let of = |verdict: Verdict| lanes().filter(|one| one.verdict == verdict).count();
    println!(
        "{} (patch {}): {} champions in {} lanes, of {} matches",
        reading.at,
        reading.patch,
        reading.champions.len(),
        lanes().count(),
        reading.matches
    );
    println!(
        "{} pass, {} tie, {} lose, {} are being measured, {} of them for want of anyone who tried",
        of(Verdict::Passes),
        of(Verdict::Ties),
        of(Verdict::Loses),
        of(Verdict::Measuring),
        lanes().filter(|one| one.untried).count()
    );
}

pub fn run(found: &str, output: &str) -> Result<(), String> {
    let output = Path::new(output);
    // One that is there and does not read stops here: it holds every reading made so far.
    let mut kept = match output.exists() {
        true => read(output)?,
        false => ProgressFile::default(),
    };
    let reading = summed(read(Path::new(found))?)?;
    if kept.readings.contains(&reading) {
        eprintln!("the same measurement is already there: this adds it once more");
    }
    show(&reading);
    add(&mut kept, reading);
    write(output, &kept)?;
    let size = std::fs::metadata(output).map_err(|e| e.to_string())?.len();
    println!("{} readings, {size} bytes", kept.readings.len());
    Ok(())
}
