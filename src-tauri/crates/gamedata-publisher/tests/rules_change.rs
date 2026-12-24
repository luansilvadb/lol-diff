//! Each rule that holds a build until it is approved, at its limit.

mod common;

use gamedata::{GoldValue, OrderedMap};
use gamedata_publisher::engine::EngineReport;
use gamedata_publisher::validate::Database;

use common::Sample;

fn edited(sample: &Sample, edit: impl FnOnce(&mut Database)) -> Vec<String> {
    let mut db = sample.database();
    edit(&mut db);
    sample.change(&db)
}

#[test]
fn more_than_one_item_in_twenty_gone() {
    let sample = Sample::new("change-items");
    let drop = |count: usize| {
        edited(&sample, |db| {
            db.items.truncate(40 - count);
            db.meta.items = 40 - count;
        })
    };
    assert_eq!(drop(2), [""; 0]);
    assert_eq!(drop(3), ["items-removed"]);
}

#[test]
fn a_number_more_than_doubled_or_less_than_halved() {
    let sample = Sample::new("change-numbers");
    let jump = ["number-jump"];
    for (hp, held) in [(1200.0, false), (1201.0, true), (300.0, false), (299.0, true), (0.0, true)] {
        let codes = edited(&sample, |db| db.champions[0].stats["hp"] = hp);
        assert_eq!(codes == jump, held, "{hp}: {codes:?}");
    }
    assert_eq!(edited(&sample, |db| db.items[0].gold["total"] = GoldValue::Amount(601.0)), jump);
    assert_eq!(edited(&sample, |db| db.items[0].features.stats["ms"] = 51.0), jump);
    // The base price or the sell value alone are not the price.
    assert_eq!(edited(&sample, |db| db.items[0].gold["base"] = GoldValue::Amount(3000.0)), [""; 0]);
    // A stat that appears or goes is a rework.
    assert_eq!(edited(&sample, |db| db.items[0].features.stats.clear()), [""; 0]);
}

#[test]
fn an_item_effect_number_that_jumps() {
    let sample = Sample::new("change-effects");
    let with = |amp: f64| {
        let mut db = sample.database();
        db.items[0].features.values = Some(OrderedMap::from([("amp".to_string(), amp)]));
        db
    };
    let context = |amp| sample.judge(&with(amp), Some(&with(10.0)), &EngineReport::default()).change.len();
    assert_eq!((context(20.0), context(21.0), context(4.0)), (0, 1, 1));
}

#[test]
fn texts_emptied_in_more_than_one_champion_in_ten() {
    let sample = Sample::new("change-texts");
    let empty = |ids: &[&str]| {
        edited(&sample, |db| {
            for id in ids {
                db.texts[0].1.champions[*id].spells[0].description.clear();
            }
        })
    };
    assert_eq!(empty(&["C00"]), [""; 0]);
    assert_eq!(empty(&["C00", "C01"]), ["texts-emptied"]);
    // What was already empty is not counted.
    let mut published = sample.database();
    for id in ["C00", "C01"] {
        published.texts[0].1.champions[id].blurb.clear();
    }
    let mut candidate = sample.database();
    for id in ["C00", "C01"] {
        candidate.texts[0].1.champions[id].blurb.clear();
    }
    assert!(sample.judge(&candidate, Some(&published), &EngineReport::default()).change.is_empty());
}

#[test]
fn more_than_a_quarter_of_the_main_builds_changed() {
    let sample = Sample::new("change-builds");
    let held = |same| {
        let engine = EngineReport { compared: 100, same_percent: Some(same), ..Default::default() };
        let verdict = sample.judge(&sample.database(), Some(&sample.database()), &engine);
        verdict.change.iter().any(|reason| reason.code == "builds-changed")
    };
    assert_eq!((held(75.0), held(74.9)), (false, true));
}

#[test]
fn the_first_publication_has_nothing_to_differ_from() {
    let sample = Sample::new("change-first");
    let mut db = sample.database();
    db.champions[0].stats["hp"] = 1_000_000.0;
    let verdict = sample.judge(&db, None, &EngineReport::default());
    assert!(verdict.hard.is_empty() && verdict.change.is_empty());
}
