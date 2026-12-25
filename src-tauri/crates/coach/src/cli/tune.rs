//! `coach tune`: the values of the simulator's knobs that real matches support.

use std::time::Instant;

use coach::facts::{compare, even_errors};
use coach::tune::{model, tune, tuning, Change, Effort, Tuned};

use super::facts::{load, rows, THREADS};

fn change(name: &str, change: Change) {
    let won = (1.0 - change.after / change.before.max(1e-9)) * 100.0;
    let (before, after) = (change.before, change.after);
    println!("| {name} | {before:.4} | {after:.4} | {won:+.1}% |");
}

fn show(found: &Tuned) {
    println!("\nError, 1 being as bad as guessing the same for everyone");
    println!("| matches | before | after | won |");
    println!("|---|---|---|---|");
    change("used", found.used);
    change("hidden", found.hidden);
    println!(
        "\n| knob | now | best | ties | found with matches hidden | matches needed | verdict |"
    );
    println!("|---|---|---|---|---|---|---|");
    for (knob, value) in found.knobs.iter().zip(&found.values) {
        let (range, ties, folds) = (&knob.range, knob.ties, knob.folds);
        let ends = [range.least, range.most];
        let verdict = if *value != range.start && ends.contains(value) {
            "move, but its range ends there: something else may be wrong"
        } else if *value != range.start {
            "move"
        } else if knob.found != range.start {
            "stays: what it wins is not there in hidden matches"
        } else {
            "stays: the matches do not define it"
        };
        println!(
            "| {} | {:.3} | {:.3} | {:.3} to {:.3} | {:.3} to {:.3} | {} | {verdict} |",
            range.name,
            range.start,
            knob.found,
            ties.0,
            ties.1,
            folds.0,
            folds.1,
            knob.needed
                .map_or("no difference seen".to_string(), |n| format!("{n:.0}")),
        );
    }
    if found.stands {
        println!(
            "\nThe gain is there in hidden matches. A person decides whether to change `combat`."
        );
    } else {
        println!("\nNothing found holds in hidden matches: every knob stays where it is.");
    }
}

pub fn run(file: &str, seed: Option<&String>) -> Result<(), String> {
    let mut effort = Effort {
        threads: THREADS,
        ..Effort::default()
    };
    if let Some(seed) = seed {
        effort.seed = seed.parse().map_err(|_| format!("{seed}: not a seed"))?;
    }
    let replays = load(file)?;
    let even = even_errors(&replays);
    let begun = Instant::now();
    let loss = |game: usize, values: &[f64]| {
        let shares = replays[game].shares(&tuning(values));
        // Refused fights were left out when the matches were read; knobs do not cause any.
        shares.map_or(1.0, |shares| replays[game].loss(&shares, &even))
    };
    let found = tune(&model(), replays.len(), &loss, &effort);
    show(&found);
    let best: Vec<f64> = found.knobs.iter().map(|knob| knob.found).collect();
    if found
        .knobs
        .iter()
        .any(|knob| knob.found != knob.range.start)
    {
        println!("\nWith the best values, over all the matches:");
        rows(&compare(&replays, &tuning(&best), THREADS));
    }
    eprintln!("{:.0} s", begun.elapsed().as_secs_f64());
    Ok(())
}
