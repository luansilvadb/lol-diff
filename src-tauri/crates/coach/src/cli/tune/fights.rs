//! The knobs with which the simulator adds most to what gold, levels and numbers say of a fight:
//! looked for in some of the matches, and tried on all the others.

use std::path::Path;

use coach::clashes::{apart, bouts, deal, groups, models, Fields, Group, Reading, There};
use coach::tune::{model, tune_together, tuning, Effort};
use combat::Tuning;

use super::show;
use crate::cli::fights::told;
use crate::cli::load::{data, typical};
use crate::cli::options::{options, Options};

/// Matches the search is made on; the rest are for judging what it finds. Its thousand questions
/// are asked of each of their fights.
const MATCHES: usize = 300;

fn side_by_side(before: &[Group], after: &[Group]) {
    println!("| fights | simulator right | then | its surprise | then | it takes off | then |");
    println!("|---|---|---|---|---|---|---|");
    for (one, other) in before.iter().zip(after) {
        let of = |group: &Group| {
            let [right, loss, gain] = [group.right[1], group.loss[0], group.gain];
            [
                format!("{:.1}", right.mean * 100.0),
                format!("{:.4}", loss.mean),
                format!("{:.4} ±{:.4}", gain.mean, gain.doubt),
            ]
        };
        let pairs = of(one).into_iter().zip(of(other));
        let pairs: Vec<String> = pairs.map(|(a, b)| format!("{a} | {b}")).collect();
        println!("| {} | {} |", one.name, pairs.join(" | "));
    }
}

pub fn run(folder: &str, args: &[String]) -> Result<(), String> {
    let asked = options(args, Options::of(Some(MATCHES)), &["--near"])?;
    let effort = Effort {
        threads: asked.threads,
        seed: asked.seed,
        // Thousands of fights tell sets apart better than dozens of matches do.
        folds: 3,
        population: 16,
        parents: 5,
        rounds: 8,
    };
    let data = data()?;
    let typical = typical(&data)?;
    let sheets = (&data.sheets, &typical);
    let folder = Path::new(folder);
    let [seen, hidden] = deal(folder, asked.matches, asked.seed, asked.threads)?;
    let there = if asked.has("--near") {
        There::Near
    } else {
        There::Fought
    };
    let seen_ones = |game: u32| seen.contains(&game);
    let mut reading = Reading {
        folder,
        there,
        takes: &seen_ones,
        threads: asked.threads,
    };
    let (fields, read) = Fields::read(sheets, &reading)?;
    told(&read, fields.fights(), fields.matches());
    let losses = |sets: &[Vec<f64>]| {
        let sets: Vec<Tuning> = sets.iter().map(|values| tuning(values)).collect();
        fields.losses(&sets)
    };
    let found = tune_together(&model(), fields.matches(), &losses, &effort);
    println!("\nWhat the simulator adds to gold, levels and numbers, 100 being what it adds today");
    println!("matches used: {:.0}", 100.0 * (1.0 - found.used.after));
    println!(
        "matches hidden from the search: {:.0}",
        100.0 * (1.0 - found.hidden.after)
    );
    show(&found);
    if !found.moved() || hidden.is_empty() {
        return Ok(());
    }
    drop(fields);
    let hidden_ones = |game: u32| hidden.contains(&game);
    reading.takes = &hidden_ones;
    let best = tuning(&found.found());
    let (before, _) = bouts(sheets, &reading, &Tuning::default())?;
    let (after, _) = bouts(sheets, &reading, &best)?;
    let (one, other) = (models(&before), models(&after));
    println!(
        "\nWith the best values, in the {} matches nobody looked at:",
        hidden.len()
    );
    side_by_side(&groups(&before, &one), &groups(&after, &other));
    let apart = apart((&before[..], &one[..]), (&after[..], &other[..]));
    println!(
        "less surprise knowing everything: {:.5} ±{:.5}",
        apart.mean, apart.doubt
    );
    Ok(())
}
