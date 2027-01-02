//! Who to pick: the lane opponent, a team of one type of damage, and what is known of the player.

mod common;

use common::*;
use engine::draft::{Draft, Taken};
use engine::roles::RolePick;
use engine::screens::{draft_board, draft_focus, DraftFocusRequest, DraftRequest};
use engine::{champion_matchups, infer_roles, pick_of, suggest_counters, CounterPick, CounterQuery, JsMap, LearningEntry, Pool};
use serde_json::json;

fn middle<'a>(facing: Option<&str>) -> CounterQuery<'a> {
    let enemies = facing.iter().map(|id| id.to_string()).collect();
    CounterQuery { draft: Draft { lane: "MIDDLE".into(), facing: facing.map(String::from), enemies, ..Draft::default() }, ..CounterQuery::default() }
}

fn suggest(query: &CounterQuery) -> Vec<CounterPick> {
    suggest_counters(&db(&[], &[]), query).unwrap()
}

fn told(picks: &[CounterPick]) -> Vec<(&str, f64)> {
    picks.iter().map(|pick| (pick.id.as_str(), pick.score)).collect()
}

fn keys(pick: &CounterPick) -> Vec<&str> {
    pick.reasons.iter().map(|reason| reason.key.as_str()).collect()
}

#[test]
fn whoever_does_well_against_the_lane_opponent_comes_first_and_says_so() {
    let picks = suggest(&middle(Some("Killer")));
    assert_eq!(told(&picks), [("Witch", 0.4), ("Me", -2.0)]);
    assert_eq!((keys(&picks[0]), keys(&picks[1])), (vec!["reason.goodAgainst"], vec!["reason.badAgainst"]));
    assert_eq!(picks[1].measured.as_ref().map(|measured| measured.matches), Some(300));
    // Nobody to face: all as good, the most at home in the lane first, and nothing measured.
    let first = suggest(&middle(None));
    assert_eq!(told(&first), [("Killer", 0.0), ("Witch", 0.0), ("Me", 0.0)]);
    assert!(first.iter().all(|pick| pick.measured.is_none()));
}

#[test]
fn a_team_that_would_deal_only_physical_damage_loses_by_it() {
    let mut query = middle(None);
    let ally = |id: &str, lane: &str| Taken { champion: id.into(), lane: Some(lane.into()) };
    query.draft.allies = vec![ally("Giant", "TOP"), ally("Plain", "JUNGLE"), ally("Archer", "BOTTOM")];
    let picks = suggest(&query);
    let killer = picks.last().unwrap();
    assert_eq!((killer.id.as_str(), killer.score, keys(killer)), ("Killer", -2.0, vec!["reason.onlyPhysical"]));
}

#[test]
fn whoever_is_taken_banned_or_not_on_the_account_is_left_out() {
    let mut query = middle(Some("Killer"));
    query.draft.banned = vec!["Witch".into()];
    assert_eq!(told(&suggest(&query)), [("Me", -2.0)]);
    query.pickable = &[Some(2.0)];
    assert!(suggest(&query).is_empty());
}

#[test]
fn what_is_known_of_the_player_counts_within_a_limit() {
    let pool: Pool = serde_json::from_value(json!({ "MIDDLE": ["Me", "Giant"] })).unwrap();
    let mastery: JsMap<Option<f64>> = [("1".to_string(), Some(900_000.0))].into_iter().collect();
    let won = json!({ "championId": "Me", "win": true, "items": [] });
    let history: Vec<Option<LearningEntry>> = serde_json::from_value(json!(vec![won; 50])).unwrap();
    let query = CounterQuery { pool: Some(&pool), mastery: Some(&mastery), history: &history, ..middle(None) };
    let picks = suggest(&query);
    assert_eq!((picks[0].id.as_str(), picks[1].id.as_str()), ("Me", "Giant"), "the pool, also where nobody else plays it");
    assert!((picks[0].score - 1.5).abs() < 0.11, "{}", picks[0].score);
    let worse = CounterQuery { pool: Some(&pool), mastery: Some(&mastery), history: &history, ..middle(Some("Killer")) };
    assert_eq!(suggest(&worse)[0].id, "Giant", "and never hides a bad matchup");
    assert!(pick_of(&db(&[], &[]), &query, "Nobody").unwrap().is_none());
}

#[test]
fn mastery_does_not_bring_in_a_champion_nobody_plays_in_the_lane() {
    let mastery: JsMap<Option<f64>> = [("6".to_string(), Some(900_000.0))].into_iter().collect();
    let picks = suggest(&CounterQuery { mastery: Some(&mastery), ..middle(None) });
    assert!(picks.iter().all(|pick| pick.id != "Archer"), "{:?}", told(&picks));
}

#[test]
fn a_champion_page_lists_only_proven_matchups() {
    let sides = |id: &str| {
        let all = champion_matchups(&db(&[], &[]), id, None);
        (all.strong.len(), all.weak.first().map(|one| (one.id.clone(), one.gold)))
    };
    assert_eq!(sides("Me"), (0, Some(("Killer".into(), -200.0))));
    assert_eq!(sides("Witch"), (0, None), "40 of gold within a margin of 50");
}

#[test]
fn the_draft_screen_faces_the_enemy_of_the_lane_or_the_one_marked() {
    let db = db(&[(USUAL, 30.0), (HOURGLASS, 10.0)], &[]);
    let request = |live: bool, marked: Option<&str>| -> DraftRequest {
        serde_json::from_value(json!({ "live": live, "allies": [], "bans": [], "myRole": "MIDDLE", "marked": marked, "pool": {}, "mastery": {},
            "pickableIds": [], "enemies": [{ "championId": "Killer", "role": "MIDDLE" }, { "championId": "Plain", "role": "TOP" }] }))
        .unwrap()
    };
    let facing = |request: &DraftRequest| draft_board(&db, request, &[]).unwrap().opponent;
    assert_eq!(facing(&request(false, None)).as_deref(), Some("Killer"));
    assert_eq!(facing(&request(true, Some("Plain"))).as_deref(), Some("Plain"));
    let focus = DraftFocusRequest { draft: request(false, None), focus: Some("Me".into()) };
    let focus = draft_focus(&db, &focus, &[]).unwrap();
    assert_eq!(focus.pick.map(|pick| pick.score), Some(-2.0));
    assert_eq!(focus.setup.build.and_then(|build| build.enemy_id).as_deref(), Some("Killer"));
}

#[test]
fn enemies_without_a_lane_get_the_one_they_play() {
    let pick = |(cell_id, (id, role)): (i64, (&str, Option<&str>))| RolePick { cell_id, champion_id: Some(id.into()), role: role.map(Into::into) };
    let lanes = |picks: Vec<(&str, Option<&str>)>| {
        let roles = infer_roles(&db(&[], &[]), &(0..).zip(picks).map(pick).collect::<Vec<_>>());
        roles.values().cloned().collect::<Vec<_>>()
    };
    assert_eq!(lanes(vec![("Archer", None), ("Healer", None), ("Giant", None)]), ["BOTTOM", "SUPPORT", "TOP"]);
    // A lane the client gave stands, and nobody else is sent there.
    let given = lanes(vec![("Me", Some("TOP")), ("Giant", None)]);
    assert!(given[0] == "TOP" && given[1] != "TOP", "{given:?}");
}
