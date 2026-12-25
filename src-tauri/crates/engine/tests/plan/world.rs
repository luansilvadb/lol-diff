//! The test database with sheets made up for it: everyone only attacks, and an item is its stats.

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use coach::{Config, Effort};
use engine::plan::{ItemQuestion, ItemSeat};
use engine::screens::MatchRequest;
use engine::Db;
use serde_json::{json, Map, Value};

use crate::common::made_up::{gear, kits};
use crate::common::{db as plain, ids, parse};

/// Who stands for each lane.
pub const CAST: [(&str, &str); 5] =
    [("TOP", "Garen"), ("JUNGLE", "XinZhao"), ("MIDDLE", "Zed"), ("BOTTOM", "Jinx"), ("SUPPORT", "Leona")];

fn read(file: &str) -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db").join(file);
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn typical(db: &Db) -> Value {
    let order = ids(db, &["Trinity Force", "Plated Steelcaps", "Black Cleaver", "Sterak's Gage", "Death's Dance", "Eclipse"]);
    let tied = ids(db, &["Titanic Hydra", "Plated Steelcaps", "Black Cleaver"]);
    let start = ids(db, &["Doran's Blade"]);
    let build = json!({ "start": start, "order": order, "runes": [], "shards": [], "spells": [],
        "ties": [{ "order": tied, "share": 0.4 }] });
    let cast = CAST.map(|(lane, id)| (lane.to_string(), json!([{ "champion": id, "share": 1.0 }])));
    let builds = CAST.map(|(lane, id)| (id.to_string(), json!({ lane: build })));
    json!({ "patch": "1.1", "cast": Map::from_iter(cast), "builds": Map::from_iter(builds), "ranks": {} })
}

/// Made once for all the tests.
pub fn db() -> &'static Db {
    static DB: OnceLock<Db> = OnceLock::new();
    DB.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
        let known = plain();
        let db = Db::read(|file| match file {
            "kits.json" => Some(kits(&read("champions.json")).to_string()),
            "gear.json" => Some(gear(&read("items.json")).to_string()),
            "typical.json" => Some(typical(&known).to_string()),
            file => fs::read_to_string(dir.join(file)).ok(),
        });
        assert!(db.book().is_some(), "the made-up sheets do not read");
        db
    })
}

/// Little work: the tests run without optimisations.
pub fn effort() -> Effort {
    let planner = Config { threads: 2, budget: 200, candidates: 4, boots_candidates: 1, finalists: 2, changes: 2 };
    Effort { planner, lineups: 1, ..Effort::default() }
}

/// Garen in the lane of the first champion the test names, everyone known.
pub fn question() -> ItemQuestion {
    let seat = |(lane, id): (&str, &str)| ItemSeat { champion: Some(id.into()), role: Some(lane.into()), ..ItemSeat::default() };
    let allies = CAST.into_iter().skip(1).map(seat).collect();
    let enemies = CAST.into_iter().map(|(lane, id)| seat((lane, if id == "Garen" { "Darius" } else { id })));
    ItemQuestion { me: seat(CAST[0]), allies, enemies: enemies.collect(), ..ItemQuestion::default() }
}

/// A match at `minute` with these items on Garen.
pub fn playing(minute: f64, gold: f64, items: &[u32]) -> MatchRequest {
    let ally = |(lane, id): &(&str, &str)| json!({ "championId": id, "name": id, "position": lane, "items": [], "level": 6 });
    let mut allies: Vec<Value> = CAST[1..].iter().map(ally).collect();
    allies.insert(0, json!({ "championId": "Garen", "name": "me", "position": "TOP", "items": items, "level": 6 }));
    parse(json!({
        "me": { "championId": "Garen", "name": "me", "position": "TOP", "items": items, "level": 6, "gold": gold,
            "abilities": { "Q": 3, "W": 1, "E": 1, "R": 1 } },
        "allies": allies,
        "enemies": [{ "championId": "Darius", "position": "TOP", "items": [], "level": 6 }],
        "buildGold": gold, "minute": minute,
    }))
}
