//! The lane opponent and the counter query of a draft, and the answer about one champion of it.

use coach::draft::Taken;
use coach::Lane;
use engine::screens::{draft_board, draft_focus, DraftFocusRequest, DraftRequest};
use serde_json::{json, Value};

use crate::common::{champ, db, parse};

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
        "pool": {}, "mastery": {}, "pickableIds": [],
    }))
}

fn zed() -> Vec<Value> {
    vec![seat("Zed", "MIDDLE", json!({}))]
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
    let query = request.counters(&[], Some("Zed"));
    assert_eq!(query.draft.banned, ["Yasuo", "Lux"]);
    assert!(query.draft.allies.is_empty(), "the player's own seat and a hover are nobody yet");
    assert_eq!(query.draft.enemies, [Taken { champion: "Zed".into(), lane: Some(Lane::Middle) }]);
    let board = draft_board(&db, &request, &[]).unwrap();
    assert!(board.all.iter().any(|pick| pick.id == "Ahri"));
    assert!(board.all.iter().all(|pick| !["Lux", "Zed", "Yasuo"].contains(&pick.id.as_str())));
}

#[test]
fn an_enemy_marked_for_the_lane_is_counted_there_and_the_one_guessed_for_it_nowhere() {
    let seats = || vec![seat("Darius", "MIDDLE", json!({})), seat("Syndra", "TOP", json!({}))];
    let lanes = |request: &DraftRequest, opponent: Option<&str>| {
        request.counters(&[], opponent).draft.enemies.into_iter().map(|enemy| enemy.lane).collect::<Vec<_>>()
    };
    assert_eq!(lanes(&draft(true, seats(), Some("Syndra")), Some("Syndra")), [None, Some(Lane::Middle)]);
    assert_eq!(lanes(&draft(true, seats(), None), None), [None, Some(Lane::Top)]);
}

#[test]
fn only_live_is_the_list_kept_to_what_the_account_may_pick() {
    let db = db();
    let ask = |live: bool| {
        let mine = vec![Some(f64::from(champ(&db, "Syndra").key))];
        let request = DraftRequest { pickable_ids: mine, ..draft(live, zed(), None) };
        draft_board(&db, &request, &[]).unwrap().all.into_iter().map(|pick| pick.id).collect::<Vec<_>>()
    };
    assert_eq!(ask(true), ["Syndra"]);
    assert!(ask(false).len() > 5);
}

#[test]
fn the_focus_answer_has_its_pick_and_a_build_against_the_lane_opponent() {
    let db = db();
    let ask = |enemies: Vec<Value>| {
        let request = DraftFocusRequest { draft: draft(true, enemies, None), focus: Some("Ahri".into()) };
        draft_focus(&db, &request, &[], None).unwrap()
    };
    let answer = ask(zed());
    let build = answer.setup.kit.expect("a kit").build;
    assert_eq!((build.enemy_id.as_deref(), build.role.as_deref()), (Some("Zed"), Some("MIDDLE")));
    assert!(answer.pick.is_some_and(|pick| pick.id == "Ahri"));
    assert_eq!(ask(Vec::new()).setup.kit.expect("a kit").build.enemy_id, None);
}
