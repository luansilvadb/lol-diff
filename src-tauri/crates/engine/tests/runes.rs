//! Rune guide: keystone tips, usual and real enemy keystones.

mod common;

use engine::knowledge::KEYSTONE_TIPS;
use engine::runes::{enemy_keystones, keystone_tip, predict_keystone, EnemyKeystone, GuideEnemy, RuneGuideQuery};
use engine::{rune_guide, Db};
use gamedata::Rune;
use serde_json::{json, Value};

use common::{champ, db as plain, missing_in_languages, parse, with_pages as db};

fn keystones(db: &Db) -> Vec<&Rune> {
    db.runes().trees.iter().filter_map(|t| t.slots.first()).flatten().collect()
}

fn keystone(db: &Db, key: &str) -> u32 {
    keystones(db).iter().find(|r| r.key == key).map(|r| r.id).expect("a keystone")
}

fn not_a_keystone(db: &Db) -> u32 {
    db.runes().trees[0].slots[1][0].id
}

fn predicted(db: &Db, champion: &str, role: Option<&str>) -> Option<u32> {
    predict_keystone(db, champ(db, champion), role)
}

fn enemies(db: &Db, list: Value) -> Vec<EnemyKeystone> {
    let list: Vec<Option<GuideEnemy>> = parse(list);
    enemy_keystones(db, &list).unwrap()
}

#[test]
fn the_rune_guide_without_enemies_has_only_the_shown_keystone_tips() {
    let guide = rune_guide(&db(), &parse(json!({ "keystones": [8112], "enemies": [] }))).unwrap();
    assert_eq!(guide.tips.keys().collect::<Vec<_>>(), [&8112]);
    assert!(guide.enemies.is_empty());
}

#[test]
fn every_keystone_in_the_database_has_curated_tips_in_every_language() {
    let db = db();
    let mut keys = Vec::new();
    for rune in keystones(&db) {
        assert!(KEYSTONE_TIPS.contains(&rune.key.as_str()), "{}", rune.key);
        let tip = keystone_tip(&db, Some(f64::from(rune.id))).unwrap().unwrap();
        keys.extend([tip.how_to_use, tip.watch]);
    }
    assert_eq!(missing_in_languages(&keys), Vec::<String>::new());
}

#[test]
fn a_keystone_tip_holds_the_use_and_watch_keys_of_the_keystone() {
    let db = db();
    let tip = keystone_tip(&db, Some(f64::from(keystone(&db, "Electrocute")))).unwrap().unwrap();
    assert_eq!((tip.how_to_use.as_str(), tip.watch.as_str()), ("rune.use.Electrocute", "rune.watch.Electrocute"));
}

#[test]
fn an_unknown_rune_or_one_outside_the_keystone_row_has_no_tip() {
    let db = db();
    assert!(keystone_tip(&db, Some(123_456.0)).unwrap().is_none());
    assert!(keystone_tip(&db, Some(f64::from(not_a_keystone(&db)))).unwrap().is_none());
}

#[test]
fn the_keystone_predicted_is_the_one_the_champion_usually_takes_in_the_role() {
    let db = db();
    let (electrocute, conqueror) = (Some(keystone(&db, "Electrocute")), Some(keystone(&db, "Conqueror")));
    assert_eq!(predicted(&db, "Zed", Some("MIDDLE")), electrocute);
    assert_eq!(predicted(&db, "Zed", Some("JUNGLE")), conqueror);
    // Where it is played most, for a role nobody told.
    assert_eq!((predicted(&db, "Syndra", None), predicted(&db, "Syndra", Some(""))), (electrocute, electrocute));
}

#[test]
fn nothing_is_predicted_of_a_champion_the_table_does_not_know_or_without_a_table() {
    assert_eq!(predicted(&db(), "Jinx", Some("BOTTOM")), None);
    assert_eq!(predicted(&plain(), "Zed", Some("MIDDLE")), None);
}

#[test]
fn an_enemys_real_keystone_wins_over_the_prediction() {
    let db = db();
    let conqueror = keystone(&db, "Conqueror");
    let list = enemies(&db, json!([{ "championId": "Syndra", "role": "MIDDLE", "keystone": conqueror }]));
    let enemy = &list[0];
    assert_eq!((enemy.keystone, enemy.predicted), (Some(f64::from(conqueror)), false));
    assert_eq!(enemy.watch.as_deref(), Some("rune.watch.Conqueror"));
}

#[test]
fn an_enemy_without_a_real_keystone_gets_the_predicted_one_marked_as_predicted() {
    let db = db();
    let electrocute = Some(f64::from(keystone(&db, "Electrocute")));
    for keystone in [Value::Null, json!(not_a_keystone(&db))] {
        let list = enemies(&db, json!([{ "championId": "Syndra", "role": "MIDDLE", "keystone": keystone }]));
        assert_eq!((list[0].keystone, list[0].predicted), (electrocute, true));
    }
}

#[test]
fn empty_slots_and_unknown_champions_are_left_out_of_the_enemy_keystones() {
    let list = enemies(&db(), json!([null, { "championId": null }, { "championId": "NotAChampion" },
        { "championId": "Zed" }]));
    assert_eq!(list.iter().map(|e| e.champion_id.as_str()).collect::<Vec<_>>(), ["Zed"]);
}

#[test]
fn the_rune_guide_skips_unknown_keystones_and_an_empty_query_gives_nothing() {
    let db = db();
    let electrocute = keystone(&db, "Electrocute");
    let guide = rune_guide(&db, &parse(json!({ "keystones": [electrocute, 123_456], "enemies": [] }))).unwrap();
    assert_eq!(guide.tips.keys().collect::<Vec<_>>(), [&electrocute]);
    let empty = rune_guide(&db, &RuneGuideQuery::default()).unwrap();
    assert!(empty.tips.is_empty() && empty.enemies.is_empty());
}
