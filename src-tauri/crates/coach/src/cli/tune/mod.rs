//! `coach tune`: the values of the simulator's knobs that real matches support.

mod fights;
mod matches;

use std::path::Path;
use std::time::Instant;

use coach::tune::Tuned;

fn show(found: &Tuned) {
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

/// A file of whole matches, or a folder of fights told one by one.
pub fn run(from: &str, args: &[String]) -> Result<(), String> {
    let begun = Instant::now();
    if Path::new(from).is_dir() {
        fights::run(from, args)?;
    } else {
        matches::run(from, args)?;
    }
    eprintln!("{:.0} s", begun.elapsed().as_secs_f64());
    Ok(())
}
