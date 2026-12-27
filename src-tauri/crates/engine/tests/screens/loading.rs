//! The lane opponent of the loading screen.

use engine::screens::loading;
use serde_json::{json, Value};

use crate::common::{db, parse};

fn opponent(me: Value, enemies: Value) -> Option<usize> {
    let request = parse(json!({ "team": { "me": me, "enemies": enemies } }));
    loading(&db(), &request).unwrap().opponent
}

#[test]
fn the_lane_opponent_is_the_first_enemy_of_the_player_position() {
    let me = json!({ "championId": "Ahri", "role": "MIDDLE" });
    let enemies = json!([
        { "championId": "Darius", "role": "TOP" },
        { "championId": "Zed", "role": "MIDDLE" },
        { "championId": "Lux", "role": "MIDDLE" },
    ]);
    assert_eq!(opponent(me.clone(), enemies), Some(1));
    assert_eq!(opponent(me, json!([{ "championId": "Darius", "role": "TOP" }])), None);
}

#[test]
fn without_the_player_position_there_is_no_lane_opponent() {
    // Neither a player without a role nor an unknown account is matched with an enemy without one.
    let enemies = json!([{ "championId": "Zed", "role": null }, { "championId": "Lux", "role": "" }]);
    assert_eq!(opponent(json!({ "championId": "Ahri", "role": null }), enemies.clone()), None);
    assert_eq!(opponent(json!({ "championId": "Ahri", "role": "" }), enemies.clone()), None);
    assert_eq!(opponent(json!({}), enemies), None);
}
