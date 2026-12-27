use std::path::Path;
use std::time::Instant;

use coach::{generate, Progress, Typical, ROUNDS};

use super::load::{data, tested, threads, write, Data};

pub fn make(data: &Data, rounds: usize) -> Result<Typical, String> {
    let tested = tested()?;
    // A fight allocates, and threads wait for each other at the allocator: on a machine with 24 of
    // them, 12 run as many fights a second as any other number, and leave the rest for others.
    let half = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2));
    let threads = threads(half);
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
    let (sheets, gear) = (&data.sheets, &data.gear);
    let table = generate(sheets, gear, Some(&tested), threads, rounds, &mut report);
    Ok(table)
}

pub fn run(output: &str, rounds: Option<&String>) -> Result<(), String> {
    let rounds = match rounds {
        Some(text) => text
            .parse()
            .map_err(|_| format!("{text}: not a number of rounds"))?,
        None => ROUNDS,
    };
    write(Path::new(output), &make(&data()?, rounds)?)
}
