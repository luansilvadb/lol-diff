//! What is known of the player, beside what the fights say.

use engine::{JsMap, LearningEntry};
use serde_json::json;

use super::world::{hand, keys, middle, suggest};
use crate::common::{champ, parse, with_pairs};

#[test]
fn the_pool_and_mastery_bring_a_champion_up_and_say_so() {
    let db = with_pairs(&hand());
    let pool = parse(json!({ "MIDDLE": ["Syndra"], "TOP": ["Ahri"] }));
    let mastery: JsMap<Option<f64>> = [(champ(&db, "Syndra").key.to_string(), Some(120_000.0))].into_iter().collect();
    let mut query = middle(&[]);
    (query.pool, query.mastery) = (Some(&pool), Some(&mastery));
    let picks = suggest(&db, &query);
    assert_eq!((picks[0].id.as_str(), keys(&picks[0])), ("Syndra", vec!["reason.inPool", "reason.mastery"]));
    assert_eq!(picks[0].score, 64.0);
    assert!(picks[1..].iter().all(|pick| pick.reasons.is_empty()));
}

#[test]
fn games_lost_with_a_champion_take_it_down() {
    let db = with_pairs(&hand());
    let lost = json!({ "championId": "Ahri", "opponentId": "Zed", "win": false, "items": [] });
    let history: Vec<Option<LearningEntry>> = parse(json!(vec![lost; 8]));
    let mut query = middle(&[]);
    query.history = &history;
    let picks = suggest(&db, &query);
    let last = picks.last().unwrap();
    assert_eq!((last.id.as_str(), keys(last)), ("Ahri", vec!["counter.history"]));
    assert!(last.score < 50.0);
}
