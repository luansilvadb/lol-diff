//! The lane opponent, the counter query and the team query of a draft.

use engine::screens::{draft_board, draft_focus, DraftFocusRequest, DraftRequest};
use engine::{Field, Names};
use serde_json::{json, Value};

use crate::common::{db, parse};

fn seat(champion: &str, role: &str, extra: Value) -> Value {
    let mut seat = json!({ "championId": champion, "role": role, "isMe": false, "hovering": false });
    seat.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
    seat
}

fn draft(live: bool, enemies: Vec<Value>, marked: Option<&str>) -> DraftRequest {
    let me = seat("Ahri", "MIDDLE", json!({ "isMe": true }));
    let lux = seat("Lux", "SUPPORT", json!({ "hovering": true }));
    parse(json!({
        "live": live, "allies": [me, lux], "enemies": enemies, "bans": ["Yasuo"], "myRole": "MIDDLE", "marked": marked,
        "pool": {}, "overrides": {}, "mastery": {}, "pickableIds": [],
    }))
}

fn zed() -> Vec<Value> {
    vec![seat("Zed", "MIDDLE", json!({}))]
}

fn names(list: &Field<Names>) -> Vec<String> {
    list.value().map(|list| list.iter().flatten().cloned().collect()).unwrap_or_default()
}

#[test]
fn by_hand_the_lane_opponent_is_whoever_holds_the_slot_of_the_player_lane() {
    let enemies = vec![seat("Teemo", "TOP", json!({})), seat("Zed", "MIDDLE", json!({}))];
    assert_eq!(draft(false, enemies, Some("Teemo")).opponent(&db()).as_deref(), Some("Zed"));
}

#[test]
fn live_the_marked_enemy_wins_and_a_guess_off_its_lane_waits_for_the_full_team() {
    let db = db();
    // Darius is never played in the middle.
    let off_role = || vec![seat("Darius", "MIDDLE", json!({}))];
    assert_eq!(draft(true, off_role(), None).opponent(&db), None);
    assert_eq!(draft(true, off_role(), Some("Darius")).opponent(&db).as_deref(), Some("Darius"));
    assert_eq!(draft(true, zed(), Some("Darius")).opponent(&db).as_deref(), Some("Zed"));
}

#[test]
fn the_counter_query_keeps_the_player_champion_as_a_candidate_and_drops_picks_and_bans() {
    let db = db();
    let request = draft(true, zed(), None);
    let query = request.counters(&db, &[], Some("Zed"), Some("MIDDLE"), request.live);
    assert_eq!(names(&query.exclude_ids), ["Lux", "Zed", "Yasuo"]);
    assert!(names(&query.ally_ids).is_empty());
    assert_eq!(names(&query.enemy_ids), ["Zed"]);
    assert!(matches!(query.pickable_ids, Field::Value(_)));
    let board = draft_board(&db, &request, &[]).unwrap();
    assert!(board.all.iter().any(|pick| pick.id == "Ahri"));
    assert!(board.all.iter().all(|pick| !["Lux", "Zed", "Yasuo"].contains(&pick.id.as_str())));
}

#[test]
fn team_notes_are_written_for_the_champion_given_beside_the_other_allies_in_the_player_lane() {
    let query = draft(true, zed(), None).team(Some("Orianna"));
    let me = query.me.value().unwrap();
    assert_eq!((me.champion_id.value(), me.role.value()), (Some(&"Orianna".to_string()), Some(&"MIDDLE".to_string())));
    let allies = query.allies.value().unwrap();
    let ally = allies[0].as_ref().unwrap();
    assert_eq!((allies.len(), ally.champion_id.value()), (1, Some(&"Lux".to_string())));
}

#[test]
fn the_focus_answer_has_the_guide_of_the_recommended_keystone_and_the_lane_opponent() {
    let db = db();
    let ask = |enemies: Vec<Value>| {
        let request = DraftFocusRequest { draft: draft(true, enemies, None), focus: Some("Ahri".into()), mine: Some("Ahri".into()), pages: None };
        draft_focus(&db, &request, &[], None).unwrap()
    };
    let answer = ask(zed());
    let kit = answer.setup.kit.expect("a kit");
    let keystone = kit.build.runes.expect("runes").selected_perk_ids[0];
    assert!(serde_json::to_value(&kit.guide.tips).unwrap().get(keystone.to_string()).is_some());
    assert_eq!(kit.guide.enemies.len(), 1);
    assert!(answer.pick.is_some_and(|pick| pick.id == "Ahri"));
    assert!(answer.briefs.get("Zed").is_some() && answer.briefs.get("Ahri").is_some());
    assert!(ask(Vec::new()).setup.kit.expect("a kit").guide.enemies.is_empty());
}
