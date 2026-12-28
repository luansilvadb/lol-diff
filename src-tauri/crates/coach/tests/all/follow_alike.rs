//! Where one of the two, items or runes, is what most people do, the other decides alone; and what
//! `coach progress` makes of each case is what the app is tested with.

use std::path::Path;
use std::process::Command;

use coach::follow::{Brought, Kind, Report, Told, BEFORE};
use serde_json::{json, Value};

use crate::common::decided::{decisions, told, World, OTHER};

const BETTER: World = World {
    worth: 25.0,
    lead: 5.0,
    greedy: 0.0,
};
const WORSE: World = World {
    worth: -25.0,
    ..BETTER
};
const NEITHER: World = World {
    worth: 0.0,
    ..BETTER
};
/// Enough for a tie to be told.
const MANY: usize = 8000;

/// The engine goes for the other item, which does what `world` says.
fn differs(world: World, count: usize) -> Vec<Told> {
    told(&decisions(world, count, 1), |_, _| OTHER, 2.0)
}

/// The engine goes for what most people do.
fn same(count: usize) -> Vec<Told> {
    told(&decisions(BETTER, count, 2), |_, usual| usual, 0.0)
}

fn report(items: &[Told], mut keystones: Vec<Told>) -> Value {
    keystones.iter_mut().for_each(|one| one.spot.step = BEFORE);
    let brought = Brought {
        keystones,
        ..Brought::default()
    };
    let when = ("2026-01-31".to_string(), "16.24".to_string());
    let plain = |_: u32| vec![Kind::Plain];
    let report = Report::new(when, (items, items), &brought, (&plain, &plain));
    serde_json::to_value(report).expect("a report is JSON")
}

fn lane(table: &Value) -> &Value {
    &table["champions"]["Champion2"]["middle"]
}

#[test]
fn a_part_that_is_what_most_people_do_leaves_the_other_to_decide() {
    for (world, verdict) in [(BETTER, "passes"), (NEITHER, "ties"), (WORSE, "loses")] {
        for items_differ in [true, false] {
            let (items, keystones) = match items_differ {
                true => (differs(world, MANY), same(MANY)),
                false => (same(MANY), differs(world, MANY)),
            };
            let table = report(&items, keystones);
            let one = lane(&table);
            assert_eq!(one["verdict"], verdict, "{items_differ} {one}");
            let (measured, silent) = match items_differ {
                true => ("wins", "runes_wins"),
                false => ("runes_wins", "wins"),
            };
            assert!(one[measured].is_number(), "{one}");
            assert!(one.get(silent).is_none(), "{one}");
            assert!(one["matches"].as_u64() > Some(0), "{one}");
        }
    }
}

#[test]
fn where_neither_differs_it_is_a_tie_of_nothing() {
    let table = report(&same(MANY), same(MANY));
    let one = lane(&table);
    assert_eq!(one["verdict"], "ties", "{one}");
    for figure in ["wins", "margin", "runes_wins", "runes_margin"] {
        assert_eq!(one[figure], 0.0, "{one}");
    }
    assert_eq!(one["matches"], MANY);
}

#[test]
fn only_a_difference_short_of_matches_or_too_few_looked_at_are_still_measured() {
    // A difference in the items, in too few matches.
    let table = report(&differs(BETTER, 40), same(MANY));
    let one = lane(&table);
    assert_eq!(one["verdict"], "measuring", "{one}");
    assert!(one.get("wins").is_none(), "{one}");
    // A handful that are all alike do not say that all are.
    let table = report(&same(20), same(20));
    assert_eq!(lane(&table)["verdict"], "measuring");
}

/// The made-up champions of `test/features/progress/measured.json`, one for each case.
fn cases() -> Vec<(&'static str, Vec<Told>, Vec<Told>)> {
    let (alike, worlds) = (|| same(MANY), [BETTER, NEITHER, WORSE]);
    let [pass, tie, lose] = worlds.map(|world| differs(world, MANY));
    let [runes_pass, runes_tie, runes_lose] = worlds.map(|world| differs(world, MANY));
    vec![
        ("ItemsPass", pass, alike()),
        ("ItemsTie", tie, alike()),
        ("ItemsLose", lose, alike()),
        ("RunesPass", alike(), runes_pass),
        ("RunesTie", alike(), runes_tie),
        ("RunesLose", alike(), runes_lose),
        ("Both", differs(BETTER, MANY), differs(BETTER, MANY)),
        ("Neither", differs(BETTER, 40), differs(BETTER, 40)),
    ]
}

/// A report with a champion for each case, each measured by itself.
fn measured() -> Value {
    let mut all = report(&differs(BETTER, MANY), Vec::new());
    let mut champions = serde_json::Map::new();
    for (name, items, keystones) in cases() {
        champions.insert(
            name.to_string(),
            json!({ "middle": lane(&report(&items, keystones)) }),
        );
    }
    all["champions"] = Value::Object(champions);
    all
}

#[test]
fn the_app_is_tested_with_what_coach_progress_makes_of_each_case() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("follow-cases");
    std::fs::create_dir_all(&folder).expect("a folder of its own");
    let (found, output) = (folder.join("conselho.json"), folder.join("progress.json"));
    let _ = std::fs::remove_file(&output);
    std::fs::write(&found, measured().to_string()).expect("written");
    let mut command = Command::new(env!("CARGO_BIN_EXE_coach"));
    let told = command.arg("progress").arg(&found).arg(&output).output();
    let told = told.expect("the command runs");
    let said = String::from_utf8_lossy(&told.stderr);
    assert!(told.status.success(), "{said}");
    let made = std::fs::read_to_string(&output).expect("it is there");
    let kept =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../test/features/progress/measured.json");
    if std::env::var_os("UPDATE_PROGRESS").is_some() {
        std::fs::write(&kept, &made).expect("written");
    }
    let kept = std::fs::read_to_string(&kept).unwrap_or_default();
    // The content, not the text: in the whole workspace `serde_json` writes keys in another order.
    let made: Value = serde_json::from_str(&made).expect("the command writes JSON");
    let kept: Value = serde_json::from_str(&kept).unwrap_or_default();
    assert_eq!(made, kept, "run with UPDATE_PROGRESS=1");
}
