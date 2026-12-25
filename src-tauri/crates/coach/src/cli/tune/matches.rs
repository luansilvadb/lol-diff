//! The knobs that make the shares of whole matches look most like the real ones.

use coach::facts::{compare, even_errors};
use coach::tune::{model, tune, tuning, Change, Effort};

use super::show;
use crate::cli::facts::{load, rows};
use crate::cli::load::{data, typical};
use crate::cli::options::{options, Options};

/// A match takes a hundred fights to be asked about once, and is asked about a thousand times.
const MATCHES: usize = 24;

fn change(name: &str, change: Change) {
    let won = (1.0 - change.after / change.before.max(1e-9)) * 100.0;
    let (before, after) = (change.before, change.after);
    println!("| {name} | {before:.4} | {after:.4} | {won:+.1}% |");
}

pub fn run(file: &str, args: &[String]) -> Result<(), String> {
    let asked = options(args, Options::of(Some(MATCHES)), &[])?;
    let effort = Effort {
        threads: asked.threads,
        seed: asked.seed,
        ..Effort::default()
    };
    let data = data()?;
    let replays = load(file, &asked, (&data, &typical(&data)?))?;
    let even = even_errors(&replays);
    let loss = |game: usize, values: &[f64]| {
        let shares = replays[game].shares(&tuning(values));
        // Refused fights were left out when the matches were read; knobs do not cause any.
        shares.map_or(1.0, |shares| replays[game].loss(&shares, &even))
    };
    let found = tune(&model(), replays.len(), &loss, &effort);
    println!("\nError, 1 being as bad as guessing the same for everyone");
    println!("| matches | before | after | won |");
    println!("|---|---|---|---|");
    change("used", found.used);
    change("hidden", found.hidden);
    show(&found);
    if found.moved() {
        println!("\nWith the best values, over all the matches:");
        rows(&compare(&replays, &tuning(&found.found()), asked.threads));
    }
    Ok(())
}
