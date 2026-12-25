//! Figures for the record, not checks: how long an answer takes, and what is lost by not looking
//! at everything. In release, over the table of `coach typical`:
//!
//! `cargo test --release -p coach --test measure --test measure_doubt -- --ignored --nocapture --test-threads=1`

mod common;

use coach::Effort;
use common::measured::{ask, compare, matches, mean, table};
use common::world;

/// As in the command, so that the time told is the one it takes.
#[cfg(feature = "cli")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[test]
#[ignore = "a measurement: run it in release"]
fn time_and_questions() {
    let Some(world) = world() else { return };
    let table = table();
    for (name, unknown) in [("everybody known", false), ("only me known", true)] {
        let (mut full, mut kept, mut calls, mut few) = (vec![], vec![], vec![], vec![]);
        for mut known in matches(world) {
            if unknown {
                (known.allies, known.enemies) = (Vec::new(), Vec::new());
            }
            let (answer, took) = ask(&world.sheets, &table, &known, &Effort::default());
            full.push(took);
            calls.push(answer.calls as f64);
            known.previous = Some(answer.previous);
            let (again, took) = ask(&world.sheets, &table, &known, &Effort::default());
            assert!(again.kept);
            kept.push(took);
            few.push(again.calls as f64);
        }
        println!(
            "{name}: {:.0} ms and {:.0} questions, at most {:.0} ms; when it only stands, {:.0} ms and {:.0} questions",
            mean(&full),
            mean(&calls),
            full.iter().copied().fold(0.0, f64::max),
            mean(&kept),
            mean(&few)
        );
    }
}

/// The usual search against one that hardly leaves anything out.
fn against_a_full_search(name: &str, unknown: bool) {
    let Some(world) = world() else { return };
    let table = table();
    let usual = Effort::default();
    let mut full = usual;
    full.planner.budget = 60_000;
    full.planner.candidates = 24;
    full.planner.boots_candidates = 6;
    full.planner.finalists = 24;
    full.planner.changes = usize::MAX;
    let mut all = Vec::new();
    for mut known in matches(world) {
        if unknown {
            (known.allies, known.enemies) = (Vec::new(), Vec::new());
        }
        let (right, _) = ask(&world.sheets, &table, &known, &full);
        let (other, _) = ask(&world.sheets, &table, &known, &usual);
        all.push((known, right, other));
    }
    let title = format!("{name}, full search against the usual");
    compare(&title, &world.sheets, &table, &all);
}

#[test]
#[ignore = "a measurement: run it in release"]
fn a_full_search_with_everybody_known() {
    against_a_full_search("everybody known", false);
}

#[test]
#[ignore = "a measurement: run it in release"]
fn a_full_search_with_only_me_known() {
    against_a_full_search("only me known", true);
}
