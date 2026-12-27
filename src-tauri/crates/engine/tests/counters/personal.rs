//! What is known of the player, beside what real matches say.

use coach::Lane;
use engine::{JsMap, LearningEntry};
use serde_json::json;

use super::world::{hand, keys, middle, of, suggest};
use crate::common::{champ, parse, with_strength};

#[test]
fn the_pool_and_mastery_bring_a_champion_up_and_say_so() {
    let db = with_strength(&hand());
    let pool = parse(json!({ "MIDDLE": ["Syndra"], "TOP": ["Ahri"] }));
    let mastery: JsMap<Option<f64>> = [(champ(&db, "Syndra").key.to_string(), Some(20_000.0))].into_iter().collect();
    let mut query = middle(&[]);
    (query.pool, query.mastery) = (Some(&pool), Some(&mastery));
    let picks = suggest(&db, &query);
    assert_eq!((picks[0].id.as_str(), keys(&picks[0])), ("Syndra", vec!["reason.inPool", "reason.mastery"]));
    assert_eq!(picks[0].score, 1.4);
    assert!(of(&picks, "Ahri").reasons.is_empty(), "in the pool of another lane");
}

#[test]
fn games_lost_with_a_champion_take_it_down() {
    let db = with_strength(&hand());
    let lost = json!({ "championId": "Ahri", "opponentId": "Zed", "win": false, "items": [] });
    let history: Vec<Option<LearningEntry>> = parse(json!(vec![lost; 8]));
    let mut query = middle(&[]);
    query.history = &history;
    let picks = suggest(&db, &query);
    let last = picks.last().unwrap();
    assert_eq!((last.id.as_str(), keys(last)), ("Ahri", vec!["counter.history"]));
    assert!(last.score < 0.0);
}

#[test]
fn nothing_known_of_the_player_hides_a_pick_that_is_clearly_worse() {
    let table = hand().with("Ahri", Lane::Middle, -1.0, 0.0).with("Orianna", Lane::Middle, 1.0, 0.0);
    let db = with_strength(&table);
    let won = json!({ "championId": "Ahri", "opponentId": "Zed", "win": true, "items": [] });
    let history: Vec<Option<LearningEntry>> = parse(json!(vec![won; 50]));
    let pool = parse(json!({ "MIDDLE": ["Ahri"] }));
    let mastery: JsMap<Option<f64>> = [(champ(&db, "Ahri").key.to_string(), Some(900_000.0))].into_iter().collect();
    let mut query = middle(&[("Zed", Lane::Middle)]);
    query.opponent = Some("Zed");
    (query.pool, query.mastery, query.history) = (Some(&pool), Some(&mastery), &history);
    let picks = suggest(&db, &query);
    let ahri = of(&picks, "Ahri");
    assert_eq!(picks[0].id, "Orianna");
    let given: f64 = ahri.reasons.iter().filter(|one| one.key != "reason.laterWeaker").filter_map(|one| one.delta).sum();
    assert!((given - 1.5).abs() < 0.11, "{given} of everything there is");
    assert!((ahri.score - (given - 1.0)).abs() < 1e-9, "and the note is what its reasons add up to");
}
