//! The lane opponent of the loading screen and the ally tip it shows first.

use engine::screens::{headline_tip, loading, LoadingAnswer};
use engine::team::AllyTip;
use engine::{TextKey, ALLY_RULES};
use serde_json::{json, Value};

use crate::common::{parse, with_pages};

fn ally(keys: &[&str]) -> AllyTip {
    let tips = keys.iter().map(|key| TextKey::new(key.to_string())).collect();
    AllyTip { champion_id: "X".to_string(), role: None, tips }
}

#[test]
fn the_tip_to_show_first_is_the_highest_ranked_rule_among_all_allies() {
    let (top, next) = (ALLY_RULES[0].0, ALLY_RULES[1].0);
    let tip = headline_tip(&[ally(&[next]), ally(&[top])]);
    assert_eq!(tip.map(|tip| tip.key), Some(top.to_string()));
    assert!(headline_tip(&[ally(&[])]).is_none());
}

fn asked(me: Value, enemies: Value) -> LoadingAnswer {
    let request = parse(json!({ "team": { "me": me, "allies": [], "enemies": enemies } }));
    loading(&with_pages(), &request).unwrap()
}

#[test]
fn the_lane_opponent_is_the_first_enemy_of_the_player_position() {
    let me = json!({ "championId": "Ahri", "role": "MIDDLE" });
    let enemies = json!([
        { "championId": "Darius", "role": "TOP" },
        { "championId": "Zed", "role": "MIDDLE" },
        { "championId": "Lux", "role": "MIDDLE" },
    ]);
    let answer = asked(me.clone(), enemies);
    assert_eq!(answer.opponent, Some(1));
    // The keystone to watch for is theirs.
    assert_eq!(answer.keystone.map(|enemy| enemy.champion_id), Some("Zed".to_string()));
    assert_eq!(asked(me, json!([{ "championId": "Darius", "role": "TOP" }])).opponent, None);
}

#[test]
fn without_the_player_position_there_is_no_lane_opponent() {
    // Neither a player without a role nor an unknown account is matched with an enemy without one.
    let enemies = json!([{ "championId": "Zed", "role": null }, { "championId": "Lux", "role": "" }]);
    assert_eq!(asked(json!({ "championId": "Ahri", "role": null }), enemies.clone()).opponent, None);
    assert_eq!(asked(json!({ "championId": "Ahri", "role": "" }), enemies.clone()).opponent, None);
    assert_eq!(asked(json!({}), enemies).opponent, None);
}
