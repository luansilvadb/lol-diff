//! How to play with each ally.

use engine::team::{AllyTip, Pick};
use engine::{ally_tips, Db, ParamValue};
use gamedata::Champion;
use serde_json::{json, Value};

use crate::common::parse;
use crate::invented::{cc_mage, champion, db_of, enchanter, jungler, marksman};

fn tips(db: &Db, me: Value, allies: Value) -> Vec<AllyTip> {
    let allies: Vec<Pick> = parse(allies);
    ally_tips(db, &parse(me), &allies)
}

fn keys(entry: &AllyTip) -> Vec<&str> {
    entry.tips.iter().map(|t| t.key.as_str()).collect()
}

fn pair(a: Champion, b: Champion) -> Db {
    db_of(&[&a, &b])
}

#[test]
fn a_marksman_is_told_to_stay_close_to_an_enchanter_support() {
    let db = pair(marksman(), enchanter());
    let me = json!({ "championId": "Ash", "role": "BOTTOM" });
    let found = tips(&db, me, json!([{ "championId": "Lulu", "role": "SUPPORT" }]));
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].champion_id.as_str(), found[0].role.as_deref()), ("Lulu", Some("SUPPORT")));
    assert_eq!(keys(&found[0]), ["tip.stayWithEnchanter"]);
    let champ = found[0].tips[0].params.as_ref().and_then(|p| p.get("champ"));
    assert_eq!(champ, Some(&ParamValue::from("Lulu")));
}

#[test]
fn a_jungler_is_told_to_gank_the_lane_of_an_ally_with_crowd_control() {
    let db = pair(jungler(), cc_mage());
    let me = json!({ "championId": "Vi", "role": "JUNGLE" });
    let found = tips(&db, me, json!([{ "championId": "Lissandra", "role": "MIDDLE" }]));
    assert_eq!(found[0].tips[0].key, "tip.gankCc");
}

#[test]
fn an_ally_gets_at_most_two_tips_in_rule_order() {
    // Matches three rules: follow the catch, wait for the engage, fight behind the frontline.
    let leona = champion("Leona", json!({ "archetypes": ["VANGUARD", "CATCHER", "TANK"], "positions": ["SUPPORT"],
        "ratings": { "toughness": 3, "control": 3 } }));
    let db = pair(marksman(), leona);
    let me = json!({ "championId": "Ash", "role": "BOTTOM" });
    let found = tips(&db, me, json!([{ "championId": "Leona", "role": "SUPPORT" }]));
    assert_eq!(keys(&found[0]), ["tip.followCatch", "tip.waitForEngage"]);
}

#[test]
fn empty_slots_and_unknown_champions_get_no_tips() {
    let db = db_of(&[&marksman()]);
    let allies = json!([{ "championId": null, "role": "SUPPORT" }, { "championId": "Nobody", "role": "TOP" }]);
    assert!(tips(&db, json!({ "championId": "Ash", "role": "BOTTOM" }), allies).is_empty());
}

#[test]
fn role_rules_apply_before_the_player_has_picked_a_champion() {
    let db = db_of(&[&cc_mage()]);
    let me = json!({ "championId": null, "role": "JUNGLE" });
    let found = tips(&db, me, json!([{ "championId": "Lissandra", "role": "MIDDLE" }]));
    assert_eq!(keys(&found[0]), ["tip.gankCc"]);
}

#[test]
fn without_a_role_or_a_champion_the_player_gets_no_tips() {
    let db = db_of(&[&enchanter()]);
    let me = json!({ "championId": null, "role": null });
    assert!(tips(&db, me, json!([{ "championId": "Lulu", "role": "SUPPORT" }])).is_empty());
}

#[test]
fn without_a_known_role_the_player_plays_the_champion_main_position() {
    let db = pair(marksman(), enchanter());
    let me = json!({ "championId": "Ash", "role": null });
    let found = tips(&db, me, json!([{ "championId": "Lulu", "role": null }]));
    assert_eq!(found[0].tips[0].key, "tip.stayWithEnchanter");
}

#[test]
fn the_player_own_champion_is_not_listed_as_an_ally() {
    let db = pair(marksman(), enchanter());
    let me = json!({ "championId": "Ash", "role": "BOTTOM" });
    assert!(tips(&db, me.clone(), json!([me])).is_empty());
}
