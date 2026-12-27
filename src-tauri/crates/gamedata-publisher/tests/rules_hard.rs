//! Each rule that makes a build unpublishable.

mod common;

use gamedata::GoldValue;
use gamedata_publisher::engine::{EngineFailure, EngineReport};
use gamedata_publisher::validate::Database;

use common::Sample;

// One edit of the sound database and the code it must raise.
fn raises(sample: &Sample, code: &str, edit: impl FnOnce(&mut Database)) {
    let mut db = sample.database();
    edit(&mut db);
    assert_eq!(sample.hard(&db), [code]);
}

#[test]
fn a_sound_database_breaks_no_rule() {
    let sample = Sample::new("hard-sound");
    assert_eq!(sample.hard(&sample.database()), [""; 0]);
}

#[test]
fn files_that_do_not_read_and_numbers_that_are_not_numbers() {
    let sample = Sample::new("hard-unread");
    let files = [
        "meta.json", "champions.json", "items.json", "runes.json", "summoners.json", "texts/pt-BR.json", "strength.json",
        "tested.json",
    ];
    for file in files {
        assert_eq!(sample.unread(file, |_| "{".into()), ["unreadable"], "{file}");
    }
    assert_eq!(sample.unread("champions.json", |t| t.replace(r#""hp":600"#, r#""hp":null"#)), ["bad-number"]);
    // The order of the keys follows the source, and the fake one's depends on how serde_json was
    // built (`cargo test --workspace` turns preserve_order on): `total` may or may not be last.
    let no_total = |t: String| {
        t.replace(r#""total":300}"#, r#""total":null}"#).replace(r#""total":300,"#, r#""total":null,"#)
    };
    assert_eq!(sample.unread("items.json", no_total), ["bad-number"]);
}

#[test]
fn no_id_twice() {
    let sample = Sample::new("hard-ids");
    raises(&sample, "duplicate-id", |db| db.champions[1].id = db.champions[0].id.clone());
    raises(&sample, "duplicate-id", |db| db.champions[1].key = db.champions[0].key);
    raises(&sample, "duplicate-id", |db| db.items[1].id = db.items[0].id);
    raises(&sample, "duplicate-id", |db| db.runes.trees[0].slots[0][0].id = db.runes.trees[0].id);
}

#[test]
fn a_champion_needs_four_abilities_a_name_and_texts_in_every_language() {
    let sample = Sample::new("hard-champions");
    let code = "champion-incomplete";
    raises(&sample, code, |db| {
        db.champions[0].spells.pop();
    });
    raises(&sample, code, |db| {
        db.texts[0].1.champions.shift_remove("C00");
    });
    raises(&sample, code, |db| db.texts[1].1.champions["C01"].name.clear());
    raises(&sample, code, |db| db.texts[1].1.champions["C01"].spells[2].name.clear());
}

#[test]
fn an_item_needs_a_name_and_texts_but_may_have_an_empty_description() {
    let sample = Sample::new("hard-items");
    let code = "item-incomplete";
    raises(&sample, code, |db| db.items[0].name_en.clear());
    raises(&sample, code, |db| {
        db.texts[0].1.items.remove(&1001);
    });
    raises(&sample, code, |db| db.texts[1].1.items.get_mut(&1001).unwrap().name.clear());
    let mut db = sample.database();
    db.texts[0].1.items.get_mut(&1001).unwrap().description.clear();
    assert_eq!(sample.hard(&db), [""; 0]);
}

#[test]
fn an_icon_that_is_missing_or_empty() {
    let sample = Sample::new("hard-icons");
    let icon = sample.folder.join("img/spell/C00Q.png");
    std::fs::write(&icon, "").unwrap();
    raises(&sample, "icon-missing", |_| {});
    std::fs::remove_file(&icon).unwrap();
    raises(&sample, "icon-missing", |_| {});
}

#[test]
fn from_and_into_must_name_an_item_the_source_knows() {
    let sample = Sample::new("hard-references");
    let mut db = sample.database();
    db.items[0].into = vec![1002, 9000];
    assert_eq!(sample.hard(&db), [""; 0], "in the shop, or declared by the source");
    raises(&sample, "broken-reference", |db| db.items[0].from = vec![9001]);
    raises(&sample, "broken-reference", |db| db.items[0].into = vec![9001]);
}

#[test]
fn numbers_are_finite_and_not_negative() {
    let sample = Sample::new("hard-numbers");
    raises(&sample, "bad-number", |db| db.champions[0].stats["hp"] = -1.0);
    raises(&sample, "bad-number", |db| db.champions[0].ratings["damage"] = f64::INFINITY);
    raises(&sample, "bad-number", |db| db.items[0].gold["total"] = GoldValue::Amount(-5.0));
    raises(&sample, "bad-number", |db| db.items[0].features.stats["ms"] = f64::NAN);
}

#[test]
fn the_database_is_whole_and_meta_says_what_it_holds() {
    let sample = Sample::new("hard-whole");
    let code = "database-incomplete";
    raises(&sample, code, |db| db.meta.champions = 9);
    raises(&sample, code, |db| db.meta.schema = Some(7));
    raises(&sample, code, |db| db.summoners.clear());
    raises(&sample, code, |db| db.runes.trees.clear());
}

#[test]
fn fewer_champions_than_published_and_a_failing_engine() {
    let sample = Sample::new("hard-fewer");
    let mut db = sample.database();
    db.champions.pop();
    db.meta.champions = 9;
    let failure = EngineFailure { reason: "boom".into(), ..Default::default() };
    let engine = EngineReport { failures: vec![failure], ..Default::default() };
    let verdict = sample.judge(&db, Some(&sample.database()), &engine);
    let codes: Vec<&str> = verdict.hard.iter().map(|reason| reason.code.as_str()).collect();
    assert_eq!(codes, ["fewer-champions", "engine-failed"]);
}
