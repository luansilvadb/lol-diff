//! Every champion for a lane in a draft, best first.

use coach::Lane;
use engine::{pick_of, Evidence};

use super::world::{hand, ids, keys, middle, of, suggest};
use crate::common::strengths::proven;
use crate::common::{champ, db, parse, with_strength};

#[test]
fn the_best_in_this_draft_comes_first_and_the_note_is_in_wins_over_the_usual_pick() {
    let hand = hand().with("Orianna", Lane::Middle, 1.0, 0.0);
    let db = with_strength(&hand.against("Syndra", "Zed", Lane::Middle, proven(230.0)));
    let picks = suggest(&db, &middle(&[("Zed", Lane::Middle)]));
    assert_eq!((picks[0].id.as_str(), picks[0].score), ("Syndra", 2.3));
    assert_eq!((picks[1].id.as_str(), picks[1].score), ("Orianna", 1.0));
    assert_eq!(of(&picks, "Ahri").score, 0.0, "as good as the usual pick");
    let first = suggest(&db, &middle(&[]));
    assert_eq!((first[0].id.as_str(), of(&first, "Syndra").score), ("Orianna", 0.0));
}

#[test]
fn a_note_says_how_many_matches_it_was_counted_from() {
    let picks = suggest(&with_strength(&hand()), &middle(&[]));
    assert_eq!(of(&picks, "Ahri").measured, Some(Evidence { matches: 500, margin: 0.1 }));
}

#[test]
fn a_champion_met_too_little_in_its_lane_is_there_as_good_as_the_usual_pick_and_says_so() {
    // Played in the middle by the database, and the table knows nothing of it there.
    let table = hand().with("Orianna", Lane::Middle, -1.0, 0.0).with("Syndra", Lane::Middle, 1.0, 0.0);
    let picks = suggest(&with_strength(&table), &middle(&[]));
    let new = of(&picks, "Zed");
    assert_eq!((new.score, new.measured.clone(), keys(&new)), (0.0, None, vec!["reason.fewMatches"]));
    let place = |id: &str| ids(&picks).iter().position(|one| *one == id);
    assert!(place("Syndra") < place("Ahri") && place("Ahri") < place("Zed") && place("Zed") < place("Orianna"));
}

#[test]
fn whoever_is_taken_banned_or_not_on_the_account_is_left_out() {
    let db = with_strength(&hand());
    let mut query = middle(&[("Ahri", Lane::Middle)]);
    query.draft.banned = vec!["Syndra".into()];
    let picks = suggest(&db, &query);
    assert!(ids(&picks).contains(&"Orianna") && !ids(&picks).iter().any(|id| ["Ahri", "Syndra"].contains(id)));
    let mine = [Some(f64::from(champ(&db, "Ahri").key))];
    query.pickable = &mine;
    assert!(suggest(&db, &query).is_empty());
}

#[test]
fn a_champion_of_the_players_pool_is_suggested_where_nobody_else_plays_it() {
    let db = with_strength(&hand().with("Garen", Lane::Top, 0.0, 0.0));
    let pool = parse(serde_json::json!({ "MIDDLE": ["Garen"] }));
    let mut query = middle(&[]);
    assert!(!ids(&suggest(&db, &query)).contains(&"Garen"));
    query.pool = Some(&pool);
    assert_eq!(ids(&suggest(&db, &query)).iter().filter(|id| **id == "Garen").count(), 1);
}

#[test]
fn any_champion_of_the_game_has_its_note_when_asked_for() {
    let db = with_strength(&hand().with("Garen", Lane::Top, 2.0, 0.0));
    let note = |id: &str| pick_of(&db, &middle(&[]), id).unwrap();
    assert!(note("Ahri").is_some_and(|pick| pick.measured.is_some()));
    // How strong it is in the top lane says nothing of the middle.
    assert!(note("Garen").is_some_and(|pick| pick.measured.is_none() && pick.score == 0.0));
    assert!(note("Nobody").is_none());
}

#[test]
fn a_database_from_before_the_table_lists_who_plays_the_lane_all_the_same() {
    let db = db();
    assert!(db.strength().is_none());
    let picks = suggest(&db, &middle(&[("Zed", Lane::Middle)]));
    assert!(picks.len() > 20);
    let middle = |id: &str| champ(&db, id).positions.iter().any(|lane| lane == "MIDDLE");
    assert!(picks.iter().all(|pick| pick.score == 0.0 && pick.measured.is_none() && middle(&pick.id)));
}

#[test]
fn a_table_that_does_not_read_is_as_none() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
    let db = engine::Db::read(|file| match file {
        "strength.json" => Some("{\"lanes\":3".into()),
        file => std::fs::read_to_string(folder.join(file)).ok(),
    });
    assert!(db.strength().is_none() && !suggest(&db, &middle(&[])).is_empty());
}
