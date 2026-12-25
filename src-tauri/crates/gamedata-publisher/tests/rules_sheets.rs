//! Each rule about the combat sheets that holds a build until it is approved, at its limit.

mod common;

use gamedata::cdn::codes;
use gamedata_publisher::engine::EngineReport;
use gamedata_publisher::validate::Database;
use serde_json::{json, Value};

use common::Sample;

fn hit(damage: f64, count: f64) -> Value {
    json!({ "kind": "Magic", "formula": { "t": [{ "c": [damage] }] }, "timing": "Instant", "when": "Always",
        "count": count, "on_hit": false, "crit": false, "source": "Damage" })
}

// The hits of the first champion's Q (`at` 1) or W (`at` 2).
fn hits(db: &mut Database, at: usize, hits: Vec<Value>) {
    db.kits["c00"]["abilities"][at]["hits"] = json!(hits);
}

// What the change rules say of a candidate, both sheets edited from the same sound database.
fn held(sample: &Sample, before: impl FnOnce(&mut Database), after: impl FnOnce(&mut Database)) -> Vec<String> {
    let (mut published, mut candidate) = (sample.database(), sample.database());
    before(&mut published);
    after(&mut candidate);
    let verdict = sample.judge(&candidate, Some(&published), &EngineReport::default());
    verdict.change.into_iter().map(|reason| reason.code).collect()
}


#[test]
fn a_champion_that_dealt_damage_and_deals_none_is_held() {
    let sample = Sample::new("sheets-damage");
    let lost = held(&sample, |db| hits(db, 1, vec![hit(100.0, 1.0)]), |db| hits(db, 1, vec![]));
    assert_eq!(lost, [codes::DAMAGE_LOST]);
    // Without the ability's damage, but with another's: that ability is the reason.
    let both = |db: &mut Database| {
        hits(db, 1, vec![hit(100.0, 1.0)]);
        hits(db, 2, vec![hit(100.0, 1.0)]);
    };
    let one = held(&sample, both, |db| hits(db, 2, vec![hit(100.0, 1.0)]));
    assert_eq!(one, [codes::SHEET_JUMP]);
}

#[test]
fn hits_or_damage_more_than_three_times_as_much_or_as_little_are_held() {
    let sample = Sample::new("sheets-jump");
    let from = |db: &mut Database| hits(db, 1, vec![hit(90.0, 1.0)]);
    let to = |damage, count| held(&sample, from, move |db| hits(db, 1, vec![hit(damage, count)]));
    // Three times is the most that passes.
    for (damage, count) in [(270.0, 1.0), (30.0, 1.0), (30.0, 3.0), (90.0, 1.0)] {
        assert_eq!(to(damage, count), Vec::<String>::new(), "{damage} x {count}");
    }
    // Damage up, damage down, and hits up with the same total.
    for (damage, count) in [(280.0, 1.0), (29.0, 1.0), (30.0, 4.0)] {
        assert_eq!(to(damage, count), [codes::SHEET_JUMP], "{damage} x {count}");
    }
    // An ability that dealt nothing and now does is a reading gained.
    let gained = held(&sample, |db| hits(db, 1, vec![]), from);
    assert_eq!(gained, Vec::<String>::new());
}

#[test]
fn a_legendary_item_that_lost_its_effects_is_held() {
    let sample = Sample::new("sheets-pieces");
    let item = |category: &'static str, pieces: Value| {
        move |db: &mut Database| {
            db.gear["items"][0]["category"] = json!(category);
            db.gear["items"][0]["pieces"] = pieces;
        }
    };
    let lost = held(&sample, item("Legendary", json!([{}])), item("Legendary", json!([])));
    assert_eq!(lost, [codes::PIECES_LOST]);
    let basic = held(&sample, item("Basic", json!([{}])), item("Basic", json!([])));
    assert_eq!(basic, Vec::<String>::new());
}

#[test]
fn more_than_one_item_in_twenty_without_a_sheet_is_held() {
    let sample = Sample::new("sheets-items");
    let without = |count| {
        held(&sample, |_| {}, move |db| {
            db.gear["items"].as_array_mut().unwrap().drain(..count);
        })
    };
    // The world has forty items.
    assert_eq!(without(2), Vec::<String>::new());
    assert_eq!(without(3), [codes::SHEETS_MISSING]);
}

#[test]
fn sheets_the_app_cannot_read_are_never_published() {
    let sample = Sample::new("sheets-unreadable");
    let mut candidate = sample.database();
    candidate.kits = json!({ "c00": { "nothing": 1 } });
    candidate.gear = json!([]);
    assert_eq!(sample.hard(&candidate), [codes::UNREADABLE]);
}
