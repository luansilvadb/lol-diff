//! Figures for the record, not checks: how long an answer takes, and what is lost by not looking
//! at everything. In release, over the table of `coach typical`:
//!
//! `cargo test --release -p coach --test measure --test measure_doubt -- --ignored --nocapture --test-threads=1`

mod common;

use coach::usual_gold;
use common::measured::{ask, compare, effort, matches, mean, table};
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
    // In a real match my gold is hardly ever the usual one, and that is more to work out.
    for (name, unknown, gold, level) in [
        ("everybody known", false, None, None),
        ("only me known", true, None, None),
        ("everybody known, 15% more gold", false, Some(1.15), None),
        (
            "everybody known, my level too, 15% more gold",
            false,
            Some(1.15),
            Some(10),
        ),
        ("only me known, 15% less gold", true, Some(0.85), None),
        (
            "only me known, my level too, 15% less gold",
            true,
            Some(0.85),
            Some(10),
        ),
    ] {
        let (mut full, mut kept, mut calls, mut few) = (vec![], vec![], vec![], vec![]);
        for mut known in matches(world) {
            if unknown {
                (known.allies, known.enemies) = (Vec::new(), Vec::new());
            }
            let lane = known.me.lane.expect("drawn with a lane");
            known.me.earned = gold.map(|share| usual_gold(lane, known.minute) * share);
            known.me.level = level.filter(|_| known.minute > 0.0);
            let (answer, took) = ask(&world.sheets, &table, &known, &effort());
            full.push(took);
            calls.push(answer.calls as f64);
            known.previous = Some(answer.previous);
            let (again, took) = ask(&world.sheets, &table, &known, &effort());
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
    let usual = effort();
    let mut full = usual.clone();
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
