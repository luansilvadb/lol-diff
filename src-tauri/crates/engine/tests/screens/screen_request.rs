//! What is kept of a question the engine failed at: enough to ask it again, and nobody in it.

use engine::plan::Plan;
use engine::screens::{champion_page, draft_board, draft_focus, loading, match_screen, roles, ScreenRequest};
use engine::Db;
use serde_json::{json, Value};

use crate::common::{db, parse};

// By which somebody could be told: names with their tags, the id of a match and the exact points of
// a champion.
const TELLS: [&str; 5] = ["Fulano", "BR1", "Sicrana", "3141592653", "234567"];

fn seat(champion: &str, role: &str, me: bool) -> Value {
    json!({ "championId": champion, "role": role, "isMe": me, "hovering": false })
}

fn drafted() -> Value {
    json!({
        "live": true, "allies": [seat("Ahri", "MIDDLE", true), seat("Lux", "SUPPORT", false)], "enemies": [seat("Zed", "MIDDLE", false)],
        "bans": ["Yasuo"], "myRole": "MIDDLE", "marked": null, "pool": { "MIDDLE": ["Syndra"] },
        "mastery": { "103": 234567, "134": 19999, "61": null, "7": 0 }, "pickableIds": [], "history": 4,
    })
}

fn history() -> Value {
    let won = |id: &str| json!({ "id": id, "championId": "Ahri", "role": "MIDDLE", "opponentId": "Zed", "win": true,
        "enemies": [{ "championId": "Zed", "position": "MIDDLE", "items": [3142] }], "items": [3089] });
    json!([won("BR1_3141592653"), won("BR1_3141592654"), won("BR1_3141592655")])
}

fn playing() -> Value {
    let ally = |name: &str, champion: &str| json!({ "championId": champion, "name": name, "position": "TOP", "items": [], "level": 6 });
    json!({
        "me": { "championId": "Ahri", "name": "Fulano#BR1", "position": "MIDDLE", "items": [1056], "level": 6, "gold": 900,
            "abilities": { "Q": 3, "W": 1, "E": 1, "R": 1 } },
        "allies": [ally("Sicrana#BR1", "Garen"), ally("Fulano#BR1", "Ahri")],
        "enemies": [{ "championId": "Zed", "position": "MIDDLE", "items": [], "level": 6, "scores": { "kills": 1 } }],
        "buildGold": 900, "minute": 8.5, "towersDown": 1,
    })
}

fn all() -> [ScreenRequest; 6] {
    let pick = |champion: &str, role: &str| json!({ "championId": champion, "role": role });
    let team = json!({ "me": pick("Ahri", "MIDDLE"), "allies": [pick("Lux", "SUPPORT")], "enemies": [{ "championId": "Zed" }] });
    [
        json!({ "screen": "draft", "asked": { "request": drafted(), "history": history() } }),
        json!({ "screen": "focus", "asked": { "history": history(),
            "request": { "draft": drafted(), "focus": "Syndra", "mine": "Ahri", "pages": { "MIDDLE": [{}] } } } }),
        json!({ "screen": "champion", "asked": { "championId": "Ahri", "enemyId": "Zed", "enemyIds": ["Zed"], "role": "MIDDLE" } }),
        json!({ "screen": "match", "asked": playing() }),
        json!({ "screen": "loading", "asked": { "team": team } }),
        json!({ "screen": "roles", "asked": { "teams": [[{ "cellId": 3, "championId": "Ahri", "role": null }]] } }),
    ]
    .map(parse)
}

fn answer(db: &Db, asked: &ScreenRequest) -> Value {
    match asked {
        ScreenRequest::Draft { request, history } => json!(draft_board(db, request, history).unwrap()),
        ScreenRequest::Focus { request, history } => json!(draft_focus(db, request, history, None).unwrap()),
        ScreenRequest::Champion(request) => json!(champion_page(db, request, None).unwrap()),
        ScreenRequest::Match(request) => json!(match_screen(db, request, &Plan::default()).unwrap()),
        ScreenRequest::Loading(request) => json!(loading(db, request).unwrap()),
        ScreenRequest::Roles(request) => json!(roles(db, request)),
    }
}

#[test]
fn what_is_kept_asks_the_same_and_tells_nobody() {
    let db = db();
    for asked in all() {
        let whole = serde_json::to_string(&asked).unwrap();
        let kept = serde_json::to_string(&asked.clone().nameless()).unwrap();
        let told: Vec<&str> = TELLS.into_iter().filter(|tell| kept.contains(tell)).collect();
        assert_eq!(told, Vec::<&str>::new(), "{kept}");
        let read = |text: &str| serde_json::from_str::<ScreenRequest>(text).unwrap();
        assert_eq!(serde_json::to_string(&read(&whole)).unwrap(), whole, "nothing is lost on the way to a file");
        // The points shown beside a pick are the rounded ones, and nothing else is another.
        let shown = answer(&db, &asked).to_string().replace("\"n\":235.0", "\"n\":200.0");
        assert_eq!(answer(&db, &read(&kept)).to_string(), shown);
    }
}

#[test]
fn i_am_still_told_from_my_allies() {
    let [_, _, _, asked, ..] = all();
    let ScreenRequest::Match(kept) = asked.nameless() else { panic!("not a match") };
    let allies: Vec<&str> = kept.allies.iter().map(|ally| ally.name.as_str()).collect();
    assert_eq!((kept.me.name.as_str(), allies), ("player 1", vec!["player 2", "player 1"]));
}

#[test]
fn points_keep_their_side_of_what_counts() {
    let [asked, ..] = all();
    let ScreenRequest::Draft { request, .. } = asked.nameless() else { panic!("not a draft") };
    let points = |key: &str| request.mastery.get(key).copied().flatten();
    assert_eq!([points("103"), points("134"), points("61"), points("7")], [Some(200000.0), Some(10000.0), None, Some(0.0)]);
}
