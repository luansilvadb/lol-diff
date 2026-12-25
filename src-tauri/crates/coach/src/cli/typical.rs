use std::path::Path;
use std::time::Instant;

use coach::{generate, Progress, Typical, ROUNDS};

use super::load::{data, Data};

pub fn make(data: &Data, rounds: usize) -> Typical {
    // A fight allocates, and threads wait for each other at the allocator: on a machine with 24 of
    // them, 12 run as many fights a second as any other number, and leave the rest for others.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2));
    let begun = Instant::now();
    let mut report = |p: Progress| {
        eprintln!(
            "round {}: {} of {} builds start differently, {:.0} s so far",
            p.round,
            p.changed,
            p.total,
            begun.elapsed().as_secs_f64()
        );
    };
    generate(&data.sheets, &data.gear, threads, rounds, &mut report)
}

pub fn write(path: &Path, table: &Typical) -> Result<(), String> {
    let told = |e: std::io::Error| format!("{}: {e}", path.display());
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(told)?;
    }
    let text = serde_json::to_string(table).map_err(|e| e.to_string())?;
    std::fs::write(path, text + "\n").map_err(told)
}

pub fn run(output: &str, rounds: Option<&String>) -> Result<(), String> {
    let rounds = match rounds {
        Some(text) => text
            .parse()
            .map_err(|_| format!("{text}: not a number of rounds"))?,
        None => ROUNDS,
    };
    write(Path::new(output), &make(&data()?, rounds))
}
