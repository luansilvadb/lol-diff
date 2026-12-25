//! What the player's own matches say of a matchup.

use engine::{counter_nudge, LearningEntry};
use serde_json::json;

use crate::common::parse;

#[test]
fn a_matchup_mostly_lost_counts_against_the_champion() {
    let game = |win: bool| json!({ "championId": "XinZhao", "opponentId": "Warwick", "win": win, "items": [] });
    let history: Vec<Option<LearningEntry>> = parse(json!([game(true), game(true), game(false), game(false), game(false)]));
    assert!(counter_nudge(Some(&history), "XinZhao", Some("Warwick")).unwrap().unwrap().delta < 0.0);
    assert_eq!(counter_nudge(Some(&history), "Garen", Some("Teemo")).unwrap(), None);
}
