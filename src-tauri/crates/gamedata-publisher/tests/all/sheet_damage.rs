//! All the damage written in a sheet, under any condition and in any piece: zeroed or far off, it
//! holds the data, or is told where only our code moved.

use std::collections::BTreeSet;

use gamedata::cdn::codes;
use gamedata_publisher::proof::Reviewed;
use gamedata_publisher::report::{Report, EXIT_SHEETS};
use gamedata_publisher::validate::Database;
use serde_json::{json, Value};

use super::common::Sample;

fn hit(damage: f64, when: &str) -> Value {
    json!({ "kind": "Magic", "formula": { "t": [{ "c": [damage] }] }, "timing": "Instant", "when": when })
}

// The first champion: a Q whose own hit lands on a condition, a piece of Q's, and a W.
fn sheet(own: f64, piece: f64) -> Value {
    let key = |slot: &str, hits: Value| json!({ "slot": slot, "ranks": 5, "hits": hits });
    json!({
        "abilities": [key("Q", json!([hit(own, "IfCondition")])), key("W", json!([hit(50.0, "Always")]))],
        "mechanics": [{ "Later": { "slot": "Q", "hits": [hit(piece, "Always")] } }],
        "proof": { "record": "as-it-was" },
    })
}

// The same with a piece of the passive's, which names no key.
fn and_passive(mut sheet: Value, piece: Value) -> Value {
    sheet["mechanics"].as_array_mut().unwrap().push(piece);
    sheet
}

// What holds `after` against `before`, and what is only told of it. `moved`: the game's data for the
// champion changed, and not only our code.
fn compared(sample: &Sample, before: Value, mut after: Value, moved: bool) -> (Vec<String>, Vec<String>) {
    let (mut published, mut candidate): (Database, Database) = (sample.database(), sample.database());
    published.kits["c00"] = before;
    if moved {
        after["proof"]["record"] = json!("moved");
    }
    candidate.kits["c00"] = after;
    let verdict = sample.judge_new_code(&candidate, &published);
    (verdict.change.into_iter().map(|reason| reason.code).collect(), verdict.code_jumps)
}

// The same against the sheet of 100 and 100.
fn judged(sample: &Sample, after: Value, moved: bool) -> (Vec<String>, Vec<String>) {
    compared(sample, sheet(100.0, 100.0), after, moved)
}

fn held(sample: &Sample, after: Value) -> Vec<String> {
    judged(sample, after, true).0
}

#[test]
fn damage_on_a_condition_or_in_a_piece_read_as_zero_or_far_off_is_held() {
    let sample = Sample::new("sheets-written");
    // A zero where at least half of it shows nowhere else is one, whatever the other half gained.
    for (own, piece) in [(0.0, 100.0), (100.0, 0.0), (0.0, 0.0), (0.0, 150.0), (150.0, 0.0), (1000.0, 100.0), (100.0, 1000.0)] {
        assert_eq!(held(&sample, sheet(own, piece)), [codes::SHEET_JUMP], "{own} + {piece}");
    }
    // Within three times, or most of it gone from one half to the other: no jump.
    for (own, piece) in [(100.0, 100.0), (300.0, 100.0), (10.0, 100.0), (0.0, 200.0), (200.0, 0.0), (0.0, 199.0), (151.0, 0.0)] {
        assert_eq!(held(&sample, sheet(own, piece)), Vec::<String>::new(), "{own} + {piece}");
    }
}

#[test]
fn damage_written_as_a_share_of_other_damage_is_held_when_zeroed_removed_or_far_off() {
    let sample = Sample::new("sheets-again");
    let again = |share: f64| {
        let piece = json!({ "of": "Magic", "kind": "True", "share": { "t": [{ "c": [share] }] } });
        and_passive(sheet(100.0, 100.0), json!({ "DealtAgain": piece }))
    };
    let against = |after, moved| compared(&sample, again(0.1), after, moved);
    for after in [again(0.0), again(1.0), sheet(100.0, 100.0)] {
        assert_eq!(against(after.clone(), true).0, [codes::SHEET_JUMP], "{after}");
    }
    assert_eq!(against(again(0.2), true), (vec![], vec![]));
    // Silenced by our code alone: held all the same. Far off and no more: told.
    assert_eq!(against(sheet(100.0, 100.0), false), (vec![codes::SHEET_JUMP.to_string()], vec![]));
    assert_eq!(against(again(1.0), false), (vec![], vec!["C00 P: 0.1 of other damage dealt again -> 1".to_string()]));
}

#[test]
fn a_share_that_only_turns_a_hit_into_another_kind_is_no_damage_of_its_own() {
    let sample = Sample::new("sheets-turned");
    let piece = json!({ "SplitsAttack": { "every": 2, "kind": "Magic", "share": { "t": [{ "c": [0.5] }] } } });
    let before = and_passive(sheet(100.0, 100.0), piece);
    assert_eq!(compared(&sample, before, sheet(100.0, 100.0), true), (vec![], vec![]));
}

#[test]
fn damage_that_went_to_a_piece_of_another_key_is_no_jump() {
    let sample = Sample::new("sheets-elsewhere");
    let after = and_passive(sheet(0.0, 100.0), json!({ "EveryNth": { "hits": [hit(100.0, "Always")] } }));
    assert_eq!(held(&sample, after), Vec::<String>::new());
}

#[test]
fn a_champion_whose_numbers_all_read_as_zero_is_held_even_by_our_code_alone() {
    let sample = Sample::new("sheets-zeroed");
    let mut after = sheet(0.0, 0.0);
    after["abilities"][1]["hits"] = json!([hit(0.0, "Always")]);
    for moved in [true, false] {
        assert_eq!(judged(&sample, after.clone(), moved), (vec![codes::DAMAGE_LOST.to_string()], vec![]));
    }
}

#[test]
fn by_our_code_alone_it_is_told_and_held_only_where_an_ability_went_to_zero() {
    let sample = Sample::new("sheets-written-ours");
    let told = |after| {
        let (held, told) = judged(&sample, after, false);
        assert_eq!(held, Vec::<String>::new());
        told
    };
    assert_eq!(told(sheet(0.0, 100.0)), ["C00 Q: 200 damage written -> 100"]);
    assert_eq!(told(sheet(1000.0, 100.0)), ["C00 Q: 200 damage written -> 1100"]);
    assert_eq!(judged(&sample, sheet(0.0, 0.0), false), (vec![codes::SHEET_JUMP.to_string()], vec![]));
}

#[test]
fn a_jump_by_our_code_fails_one_run_and_is_only_listed_by_the_next() {
    let sample = Sample::new("sheets-told-once");
    let mut told = BTreeSet::new();
    let mut run = |own| {
        let mut report = Report::default();
        report.sheets_proved(&Reviewed::default(), &mut told);
        report.sheets_jumped(judged(&sample, sheet(own, 100.0), false).1, &mut told);
        (report.exit_code(), report.jumped.len())
    };
    assert_eq!(run(0.0), (EXIT_SHEETS, 1));
    // Still there with its numbers moved: not news.
    assert_eq!(run(5000.0), (0, 1));
    assert_eq!(run(5000.0), (0, 1));
}
