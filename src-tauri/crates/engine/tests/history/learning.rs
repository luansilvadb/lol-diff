//! Match recording and learning from the player's history.

use engine::history::Context;
use engine::{counter_nudge, item_lessons, LearningEntry};
use serde_json::{json, Value};

use crate::common::{build, db, id, parse};

#[test]
fn items_won_with_in_similar_matches_gain_value_lost_ones_lose_it() {
    let db = db();
    let cleaver = id(&db, "Black Cleaver");
    let eclipse = id(&db, "Eclipse");
    let game = |win: bool, items: [u32; 1]| {
        json!({ "championId": "XinZhao", "opponentId": "Warwick", "win": win, "items": items,
            "enemies": [{ "championId": "Warwick" }] })
    };
    let games = Value::Array(vec![
        game(true, [eclipse]), game(true, [eclipse]),
        game(false, [cleaver]), game(false, [cleaver]), game(false, [cleaver]),
    ]);
    let history: Vec<Option<LearningEntry>> = parse(games.clone());
    let enemy_ids = [Some("Warwick".to_string())];
    let context = Context { enemy_id: Some("Warwick"), enemy_ids: &enemy_ids };
    let lessons = item_lessons(Some(&history), "XinZhao", &context).unwrap();
    let bonus = |item: u32| lessons.get(&item.to_string()).unwrap().bonus;
    assert!(bonus(eclipse) > 0.0 && bonus(cleaver) < 0.0);

    let request = json!({ "championId": "XinZhao", "enemyId": "Warwick", "role": "JUNGLE" });
    let plain = build(&db, request.clone());
    let mut with_history = request;
    with_history["history"] = games;
    let learned = build(&db, with_history);
    assert!(plain.core.iter().any(|c| c.id == cleaver));
    assert!(learned.full.contains(&eclipse));

    assert!(counter_nudge(Some(&history), "XinZhao", Some("Warwick")).unwrap().unwrap().delta < 0.0);
    assert_eq!(counter_nudge(Some(&history), "Garen", Some("Teemo")).unwrap(), None);
}
