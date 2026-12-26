//! Every champion for a lane in a draft, best first.

use coach::Lane;
use engine::pick_of;

use super::world::{hand, ids, middle, suggest, ALIKE};
use crate::common::{champ, db, parse, with_pairs};

#[test]
fn the_best_in_this_draft_comes_first_and_the_usual_pick_has_half_the_points() {
    let db = with_pairs(&hand().with("Zed", "MIDDLE", ALIKE).against("Syndra", "Zed", [3.0, 0.0, 0.0]));
    let picks = suggest(&db, &middle(&[("Zed", Lane::Middle)]));
    assert_eq!(picks[0].id, "Syndra");
    assert!(picks[0].score > 55.0 && picks[1].score < 50.0, "{picks:?}");
    let alike = suggest(&with_pairs(&hand()), &middle(&[]));
    assert!(alike.iter().all(|pick| pick.score == 50.0), "{alike:?}");
}

#[test]
fn an_enemy_of_another_lane_changes_the_order() {
    let db = with_pairs(&hand().with("Jinx", "BOTTOM", ALIKE).against("Orianna", "Jinx", [0.0, 0.0, 3.0]));
    let first = |enemies: &[(&str, Lane)]| suggest(&db, &middle(enemies))[0].id.clone();
    assert_eq!(first(&[("Jinx", Lane::Bottom)]), "Orianna");
    let picks = suggest(&db, &middle(&[("Jinx", Lane::Bottom)]));
    assert!(picks[0].score > picks[1].score + 5.0);
}

#[test]
fn whoever_is_taken_banned_or_not_on_the_account_is_left_out() {
    let db = with_pairs(&hand());
    let mut query = middle(&[("Ahri", Lane::Middle)]);
    assert!(!ids(&suggest(&db, &query)).contains(&"Ahri"));
    query.draft.banned = vec!["Syndra".into()];
    assert_eq!(ids(&suggest(&db, &query)), ["Orianna"]);
    let mine = [Some(f64::from(champ(&db, "Ahri").key))];
    query.pickable = &mine;
    assert!(suggest(&db, &query).is_empty());
}

#[test]
fn a_champion_of_the_players_pool_is_suggested_where_nobody_else_plays_it() {
    let db = with_pairs(&hand().with("Garen", "TOP", ALIKE));
    let pool = parse(serde_json::json!({ "MIDDLE": ["Garen"] }));
    let mut query = middle(&[]);
    assert!(!ids(&suggest(&db, &query)).contains(&"Garen"));
    query.pool = Some(&pool);
    assert_eq!(ids(&suggest(&db, &query)).iter().filter(|id| **id == "Garen").count(), 1);
}

#[test]
fn one_champion_has_its_note_even_out_of_its_lane_and_one_nobody_can_simulate_has_none() {
    let db = with_pairs(&hand().with("Garen", "TOP", ALIKE));
    let note = |id: &str| pick_of(&db, &middle(&[]), id).unwrap();
    assert!(note("Garen").is_some() && note("Ahri").is_some());
    assert!(note("Teemo").is_none() && note("Nobody").is_none());
}

#[test]
fn a_database_without_pairs_lists_who_plays_the_lane_all_the_same() {
    let db = db();
    let picks = suggest(&db, &middle(&[("Zed", Lane::Middle)]));
    assert!(picks.len() > 20);
    let middle = |id: &str| champ(&db, id).positions.iter().any(|lane| lane == "MIDDLE");
    assert!(picks.iter().all(|pick| pick.score == 50.0 && middle(&pick.id)));
}
