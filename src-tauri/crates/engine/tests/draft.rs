//! Who to pick: everybody of the draft, a team of one type of damage, and the pool the player chose.

mod common;

use common::*;
use engine::draft::{Draft, Taken};
use engine::roles::RolePick;
use engine::screens::{draft_board, draft_focus, DraftFocusRequest, DraftRequest};
use engine::{champion_matchups, infer_roles, pick_of, suggest_counters, CounterPick, CounterQuery, Db, Pool};
use serde_json::{json, Value};

fn taken(id: &str, lane: &str) -> Taken {
    Taken { champion: id.into(), lane: Some(lane.into()) }
}

fn middle<'a>(facing: Option<&str>) -> CounterQuery<'a> {
    let enemies = facing.iter().map(|id| taken(id, "MIDDLE")).collect();
    CounterQuery { draft: Draft { lane: "MIDDLE".into(), facing: facing.map(String::from), enemies, ..Draft::default() }, ..CounterQuery::default() }
}

fn suggest(query: &CounterQuery) -> Vec<CounterPick> {
    suggest_counters(&db(&[], &[]), query)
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
    assert!(picks.iter().all(|pick| pick.measured));
    // Nobody to face: all as good, the most at home in the lane first, and nothing measured.
    let first = suggest(&middle(None));
    assert_eq!(told(&first), [("Killer", 0.0), ("Witch", 0.0), ("Me", 0.0)]);
    assert!(first.iter().all(|pick| !pick.measured));
}

/// The small game where magic damage beats the tough, assassins go well with healers, and Witch does
/// better than that against the tough.
fn crossed() -> Db {
    let table = |cells: &[(usize, usize, f64)]| {
        let mut table = [[0.0; 8]; 8];
        cells.iter().for_each(|(a, b, wins)| table[*a][*b] = *wins);
        table
    };
    let lanes = ["TOP", "JUNGLE", "MIDDLE", "BOTTOM", "SUPPORT"];
    let usual: serde_json::Map<String, Value> = lanes.iter().map(|lane| (lane.to_string(), json!([0; 8].to_vec()))).collect();
    let crosses = json!({ "usual": usual, "against": table(&[(0, 4, 1.0), (4, 0, -1.0)]), "beside": table(&[(2, 7, 0.5), (7, 2, 0.5)]),
        "own": { "Witch": table(&[(0, 4, 0.2)])[..2] } });
    let mut files = files(&[], &[]);
    files.iter_mut().find(|(name, _)| *name == "matchups.json").unwrap().1["crosses"] = crosses;
    Db::read(|name| files.iter().find(|(file, _)| *file == name).map(|(_, value)| value.to_string()))
}

#[test]
fn everybody_in_the_draft_counts_and_not_only_the_lane_opponent() {
    let list = |allies: &[Taken], enemies: &[Taken]| {
        let draft = Draft { lane: "MIDDLE".into(), allies: allies.to_vec(), enemies: enemies.to_vec(), ..Draft::default() };
        suggest_counters(&crossed(), &CounterQuery { draft, ..CounterQuery::default() })
    };
    let (tough, healer) = (taken("Giant", "TOP"), taken("Healer", "SUPPORT"));
    let enemy = list(&[], std::slice::from_ref(&tough));
    assert_eq!(told(&enemy), [("Witch", 3.6), ("Me", 3.0), ("Killer", 0.0)]);
    assert_eq!(serde_json::to_value(&enemy[0].reasons).unwrap(), json!([{ "delta": 3.6, "key": "reason.goodAgainst", "params": { "champs": "Giant" } }]));
    let ally = list(std::slice::from_ref(&healer), &[]);
    assert_eq!((told(&ally)[0], keys(&ally[0])), (("Killer", 1.0), vec!["reason.goodWith"]));
    // On the other side of the same two, what one wins the other loses.
    let other = Draft { lane: "TOP".into(), enemies: vec![taken("Witch", "MIDDLE")], ..Draft::default() };
    let giant = pick_of(&crossed(), &CounterQuery { draft: other, ..CounterQuery::default() }, "Giant").unwrap();
    assert_eq!((giant.score, keys(&giant)), (-3.6, vec!["reason.badAgainst"]));
    assert_eq!(told(&list(&[healer], &[tough])), [("Witch", 3.6), ("Me", 3.0), ("Killer", 1.0)]);
}

#[test]
fn a_team_that_would_deal_only_physical_damage_loses_by_it() {
    let mut query = middle(None);
    query.draft.allies = vec![taken("Giant", "TOP"), taken("Plain", "JUNGLE"), taken("Archer", "BOTTOM")];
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
fn the_pool_goes_ahead_of_who_is_about_as_good_and_never_hides_a_bad_matchup() {
    let pool: Pool = serde_json::from_value(json!({ "MIDDLE": ["Me", "Giant"] })).unwrap();
    let first = suggest(&CounterQuery { pool: Some(&pool), ..middle(None) });
    assert_eq!(told(&first)[..2], [("Me", 1.0), ("Giant", 1.0)], "also where nobody else plays it");
    let worse = CounterQuery { pool: Some(&pool), ..middle(Some("Killer")) };
    assert_eq!(told(&suggest(&worse)), [("Giant", 1.0), ("Witch", 0.4), ("Me", -1.0)]);
    assert!(pick_of(&db(&[], &[]), &worse, "Nobody").is_none());
}

#[test]
fn a_champion_nobody_plays_in_the_lane_is_no_suggestion_for_having_been_met_there() {
    assert!(suggest(&middle(None)).iter().all(|pick| pick.id != "Archer"));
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
        serde_json::from_value(json!({ "live": live, "allies": [], "bans": [], "myRole": "MIDDLE", "marked": marked, "pool": {},
            "pickableIds": [], "enemies": [{ "championId": "Killer", "role": "MIDDLE" }, { "championId": "Plain", "role": "TOP" }] }))
        .unwrap()
    };
    let facing = |request: &DraftRequest| draft_board(&db, request).opponent;
    assert_eq!(facing(&request(false, None)).as_deref(), Some("Killer"));
    assert_eq!(facing(&request(true, Some("Plain"))).as_deref(), Some("Plain"));
    let focus = DraftFocusRequest { draft: request(false, None), focus: Some("Me".into()) };
    let focus = draft_focus(&db, &focus);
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
