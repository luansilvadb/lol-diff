//! The question behind each screen's request.

use engine::plan::{draft_question, lane_question, match_question, ItemQuestion, ItemSeat, MatchMemory};
use serde_json::{json, Value};

use crate::common::{id, parse};
use crate::world::{db, playing};

fn seats(list: &[ItemSeat]) -> Vec<(&str, Option<&str>)> {
    list.iter().map(|seat| (seat.champion.as_deref().unwrap_or("?"), seat.role.as_deref())).collect()
}

#[test]
fn a_champion_page_asks_about_its_lane_and_whoever_else_is_known() {
    let ask = |enemy: Value, role: Value| {
        let request = json!({ "championId": "Garen", "enemyId": enemy, "enemyIds": ["Darius", "Zed", ""], "role": role, "overrides": {} });
        lane_question(db(), &parse(request))
    };
    let asked = ask(json!("Darius"), json!("TOP"));
    assert_eq!(asked.me.role.as_deref(), Some("TOP"));
    // The lane of the others is theirs to say.
    assert_eq!(seats(&asked.enemies), [("Darius", Some("TOP")), ("Zed", None)]);
    let blind = ask(Value::Null, Value::Null);
    assert_eq!(blind.me.role.as_deref(), Some("TOP"), "where it is played most");
    assert_eq!(seats(&blind.enemies), [("Darius", None), ("Zed", None)]);
}

fn draft(live: bool, marked: Value, focus: Value) -> Option<ItemQuestion> {
    let seat = |id: &str, role: &str| json!({ "championId": id, "role": role, "isMe": false, "hovering": false });
    let mut hovering = seat("Leona", "SUPPORT");
    hovering["hovering"] = json!(true);
    let mut me = seat("Garen", "TOP");
    me["isMe"] = json!(true);
    let request = json!({
        "draft": { "live": live, "allies": [me, seat("XinZhao", "JUNGLE"), hovering, { "championId": null, "role": "MIDDLE" }],
            "enemies": [seat("Teemo", "TOP"), seat("Darius", "JUNGLE")], "bans": [], "myRole": "TOP", "marked": marked,
            "pool": {}, "overrides": {}, "mastery": {}, "pickableIds": [] },
        "focus": focus,
    });
    draft_question(db(), &parse(request))
}

#[test]
fn a_draft_asks_about_the_champion_in_focus_with_everyone_who_has_picked() {
    let asked = draft(true, Value::Null, json!("Jinx")).unwrap();
    assert_eq!((asked.me.champion.as_deref(), asked.me.role.as_deref()), (Some("Jinx"), Some("TOP")));
    assert_eq!(seats(&asked.allies), [("XinZhao", Some("JUNGLE"))], "one only hovered may still change");
    assert_eq!(seats(&asked.enemies), [("Teemo", Some("TOP")), ("Darius", Some("JUNGLE"))]);
    // The enemy marked as the opponent has the lane, and nobody else.
    let marked = draft(true, json!("Darius"), json!("Jinx")).unwrap();
    assert_eq!(seats(&marked.enemies), [("Teemo", None), ("Darius", Some("TOP"))]);
    assert_eq!(draft(true, Value::Null, Value::Null), None);
}

#[test]
fn a_match_asks_with_all_the_game_tells() {
    let db = db();
    let long_sword = id(db, "Long Sword");
    let mut request = playing(7.5, 640.0, &[long_sword, 2003, 3340]);
    request.towers_down = Some(3.0);
    request.me.runes = [8010, 9111, 9104, 8299, 8444, 8451, 5008, 5010, 5001].map(|id| Some(f64::from(id))).to_vec();
    request.me.spells = vec![Some(4.0), Some(12.0)];
    request.enemies[0].keystone = Some(8010.0);
    let mut memory = MatchMemory::default();
    memory.follow(db, db.book().unwrap(), &request);
    let asked = match_question(db, &request, &memory);
    assert_eq!((asked.minute, asked.gold, asked.towers_down), (7.5, Some(640.0), Some(3)));
    let me = &asked.me;
    let held: Vec<u32> = me.items.iter().flatten().map(|item| item.id).collect();
    assert_eq!(held, [long_sword], "potions and wards come and go");
    assert_eq!((me.level, me.ranks), (Some(6), Some([3, 1, 1, 1])));
    assert_eq!((me.runes.as_ref().unwrap().len(), me.shards.as_deref()), (6, Some(&[5008, 5010, 5001][..])));
    assert_eq!(me.spells.as_deref(), Some(&[4, 12][..]));
    assert_eq!(asked.allies.len(), 4, "I am not my own ally");
    assert_eq!((asked.enemies[0].keystone, asked.enemies[0].level), (Some(8010), Some(6)));
}
