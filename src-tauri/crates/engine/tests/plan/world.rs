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

/// What the table says everyone takes. Nothing here is worth more than Conqueror.
pub const PAGE: [u32; 6] = [8437, 8446, 8429, 8451, 9111, 9104];
pub const SHARDS: [u32; 3] = [5008, 5008, 5011];
pub const SPELLS: [u32; 2] = [4, 12];
pub const SKILLS: &str = "QWEQQRQWQWRWWEEREE";
const CONQUEROR: u32 = 8010;
/// The rune with the free boots.
pub const FOOTWEAR: u32 = 8304;

/// Who stands for each lane.
pub const CAST: [(&str, &str); 5] =
    [("TOP", "Garen"), ("JUNGLE", "XinZhao"), ("MIDDLE", "Zed"), ("BOTTOM", "Jinx"), ("SUPPORT", "Leona")];

fn file(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db").join(name)).unwrap()
}

fn read(name: &str) -> Vec<Value> {
    serde_json::from_str(&file(name)).unwrap()
}

// A rune or a shard is a little of a stat, and one keystone a lot of it.
fn runes(mut gear: Value) -> Value {
    let piece = |amount: u32| json!([{ "name": "made up", "trigger": "Always", "on": "Owner",
        "effects": [{ "Grant": { "stat": "AttackDamage", "amount": { "t": [{ "c": [amount] }] }, "seconds": null } }] }]);
    let trees: Value = serde_json::from_str(&file("runes.json")).unwrap();
    let mut out = Vec::new();
    for tree in trees["trees"].as_array().unwrap() {
        for (row, runes) in tree["slots"].as_array().unwrap().iter().enumerate() {
            out.extend(runes.as_array().unwrap().iter().map(|rune| {
                let amount = if rune["id"] == CONQUEROR { 60 } else { 1 };
                let mut pieces = piece(amount);
                if rune["id"] == FOOTWEAR {
                    pieces[0]["conditions"] = json!([{ "AfterMinutes": 12.0 }]);
                }
                json!({ "id": rune["id"], "name": rune["nameEn"], "tree": tree["id"], "row": row, "pieces": pieces })
            }));
        }
    }
    gear["runes"] = json!(out);
    gear["shards"] = [5001, 5005, 5007, 5008, 5010, 5011, 5013].map(|id| json!({ "id": id, "name": "made up", "pieces": piece(1) })).into();
    gear
}

fn typical(db: &Db) -> Value {
    let order = ids(db, &["Trinity Force", "Plated Steelcaps", "Black Cleaver", "Sterak's Gage", "Death's Dance", "Eclipse"]);
    let tied = ids(db, &["Titanic Hydra", "Plated Steelcaps", "Black Cleaver"]);
    let start = ids(db, &["Doran's Blade"]);
    let build = |spells: [u32; 2]| json!({ "start": start, "order": order, "runes": PAGE, "shards": SHARDS, "spells": spells,
        "skills": SKILLS, "ties": [{ "order": tied, "share": 0.4 }] });
    let cast = CAST.map(|(lane, id)| (lane.to_string(), json!([{ "champion": id, "share": 1.0 }])));
    let builds = CAST.map(|(lane, id)| (id.to_string(), json!({ lane: build(if lane == "JUNGLE" { [4, 11] } else { SPELLS }) })));
    json!({ "patch": "1.1", "cast": Map::from_iter(cast), "builds": Map::from_iter(builds), "ranks": {} })
}

fn with_typical(typical: &Value) -> Db {
    with_sheets(typical, &kits(&read("champions.json")))
}

fn with_sheets(typical: &Value, kits: &Value) -> Db {
    with_gear(typical, kits, &runes(gear(&read("items.json"))))
}

fn with_gear(typical: &Value, kits: &Value, gear: &Value) -> Db {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/db");
    let db = Db::read(|file| match file {
        "kits.json" => Some(kits.to_string()),
        "gear.json" => Some(gear.to_string()),
        "typical.json" => Some(typical.to_string()),
        file => fs::read_to_string(dir.join(file)).ok(),
    });
    assert!(db.book().is_some(), "the made-up sheets do not read");
    db
}

/// Made once for all the tests.
pub fn db() -> &'static Db {
    static DB: OnceLock<Db> = OnceLock::new();
    DB.get_or_init(|| with_typical(&typical(&plain())))
}

/// The same where whoever plays Garen at the top and makes one of these choices, each the first of
/// its list, buys none of the items after it. An ability finished first is its place, from 1.
pub fn db_of_ways(choices: &[&[u32]]) -> Db {
    with_typical(&of_ways(choices))
}

fn of_ways(choices: &[&[u32]]) -> Value {
    let mut typical = typical(&plain());
    typical["tested"] = json!({ "choices": { "Garen": { "TOP": [choices, []] } } });
    typical
}

/// The same where only one of `group` may be held, as the made up sheets say of boots alone.
pub fn db_of_a_group(group: &[u32]) -> Db {
    let mut gear = runes(gear(&read("items.json")));
    for item in gear["items"].as_array_mut().unwrap() {
        if group.iter().any(|&id| item["id"] == id) {
            item["limits"] = json!([{ "group": "made up", "max": 1 }]);
        }
    }
    with_gear(&typical(&plain()), &kits(&read("champions.json")), &gear)
}

/// `db_of_ways` where Garen has an E that hits far harder, and takes far more of his ability power,
/// the further it is ranked up: unlike the others, the order gone by changes what is worth buying.
pub fn db_of_a_caster(choices: &[&[u32]]) -> Db {
    let power = json!({ "c": [0.2, 0.8, 1.4, 2.0, 2.6], "x": [{ "Stat": { "stat": "AbilityPower" } }] });
    let hit = json!({ "kind": "Magic", "formula": { "t": [{ "c": [20, 150, 300, 450, 600] }, power] },
        "timing": "Instant", "when": "Always", "count": 1.0, "on_hit": false, "crit": false, "source": "made up" });
    let e = json!({ "slot": "E", "spell": "made up", "ranks": 5, "cooldown": [3.0], "resource": "None",
        "cast_time": 0.25, "range": 600.0, "missile_speed": null, "target": "Single", "hits": [hit] });
    let mut sheets = kits(&read("champions.json"));
    sheets["garen"]["abilities"] = json!([e]);
    with_sheets(&of_ways(choices), &sheets)
}

/// The first item of `order` that is not a pair of boots, and whether it gives ability power.
pub fn first_item(order: &[u32]) -> (u32, bool) {
    let items = read("items.json");
    let found = order.iter().find_map(|&id| {
        let item = items.iter().find(|one| one["id"] == id)?;
        let boots = item["category"].as_str().is_some_and(|category| category.starts_with("boots"));
        (!boots).then(|| (id, item["features"]["stats"]["ap"].as_f64() > Some(0.0)))
    });
    found.expect("an item beside the boots")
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
