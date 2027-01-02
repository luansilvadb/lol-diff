//! A small game: a champion for each thing the rules look at, and an item that answers each.
// Each test binary uses its own part of this.
#![allow(dead_code)]

use engine::builds::{Match, Seat};
use engine::Db;
use serde_json::{json, Value};

pub const USUAL: u32 = 10;
pub const HOURGLASS: u32 = 11;
pub const VEIL: u32 = 12;
pub const WOUND: u32 = 13;
pub const PIERCER: u32 = 14;
pub const BURNER: u32 = 15;
pub const FANG: u32 = 16;
pub const PLATE: u32 = 17;
pub const BREAKER: u32 = 18;
pub const MAIL: u32 = 19;
pub const CLOAK: u32 = 20;
/// Turns into `GROWN`, which no shop lists.
pub const GROWER: u32 = 21;
pub const GROWN: u32 = 99;
pub const TOME: u32 = 50;
/// What `GROWER` is made of besides, and gathers as it does.
pub const TEAR: u32 = 51;
pub const BOOTS: u32 = 1001;
pub const SWIFT: u32 = 60;
pub const STEEL: u32 = 61;
pub const RING: u32 = 1056;

fn champion((key, id, tag, damage, traits, toughness): (u32, &str, &str, &str, Value, u32)) -> Value {
    let lane = match tag {
        "Mage" | "Assassin" => "MIDDLE",
        "Marksman" => "BOTTOM",
        "Support" => "SUPPORT",
        _ => "TOP",
    };
    let spell = |key: &str| json!({ "key": key, "cooldown": "", "cost": "", "range": "", "maxrank": 5, "icon": "", "labels": [] });
    json!({ "id": id, "key": key, "tags": [tag], "info": {}, "positions": [lane], "positionRates": null,
        "stats": { "hp": 600, "hpperlevel": 100, "armor": 30, "armorperlevel": 4, "spellblock": 30, "spellblockperlevel": 1.3 },
        "attackType": "RANGED", "damageType": damage, "ratings": { "toughness": toughness }, "passiveIcon": "",
        "spells": (["Q", "W", "E", "R"].map(spell)), "traits": traits, "icon": "" })
}

fn item((id, name, category, price, stats, flags): (u32, &str, &str, u32, Value, Value)) -> Value {
    let from = match id {
        USUAL..=GROWER => vec![TOME],
        SWIFT | STEEL => vec![BOOTS],
        _ => vec![],
    };
    json!({ "id": id, "nameEn": name, "gold": { "base": (if from.is_empty() { price } else { price / 4 }), "total": price },
        "tags": [], "from": from, "into": [], "category": category, "becomes": (if id == GROWER { vec![GROWN] } else { vec![] }),
        "alone": (match id {
            HOURGLASS | VEIL => vec!["Guard"],
            GROWER | TEAR => vec!["TearItems"],
            _ => vec![],
        }),
        "features": { "stats": stats, "flags": flags, "passives": [] }, "icon": "" })
}

/// Every file of its database. `first` and `later` are the lists the mage starts from.
pub fn files(first: &[(u32, f64)], later: &[(u32, f64)]) -> Vec<(&'static str, Value)> {
    let champions = [
        (1, "Me", "Mage", "AP", json!({}), 1),
        (2, "Witch", "Mage", "AP", json!({}), 1),
        (3, "Killer", "Assassin", "AD", json!({}), 1),
        (4, "Healer", "Support", "AP", json!({ "heal": 2 }), 1),
        (5, "Giant", "Tank", "AD", json!({}), 3),
        (6, "Archer", "Marksman", "AD", json!({}), 1),
        (7, "Warden", "Support", "AP", json!({ "shield": 2 }), 1),
        (8, "Jailer", "Support", "AP", json!({ "hardCC": 4 }), 1),
        (9, "Plain", "Fighter", "AD", json!({}), 1),
    ];
    let items = [
        (USUAL, "Usual", "legendary", 3000, json!({ "ap": 100 }), json!({})),
        (HOURGLASS, "Hourglass", "legendary", 3000, json!({ "ap": 80, "armor": 50 }), json!({ "stasis": true })),
        (VEIL, "Veil", "legendary", 3000, json!({ "ap": 80, "mr": 50 }), json!({ "spellshield": true })),
        (WOUND, "Wound", "legendary", 3000, json!({ "ap": 80 }), json!({ "grievous": true })),
        (PIERCER, "Piercer", "legendary", 3000, json!({ "ap": 80, "magicPen": 40 }), json!({})),
        (BURNER, "Burner", "legendary", 3000, json!({ "ap": 80 }), json!({ "maxHpDamage": true })),
        (FANG, "Fang", "legendary", 3000, json!({ "ap": 80, "magicPenFlat": 15 }), json!({ "execute": true })),
        (PLATE, "Plate", "legendary", 3000, json!({ "ap": 80 }), json!({ "antiAttackSpeed": true })),
        (BREAKER, "Breaker", "legendary", 3000, json!({ "ap": 80 }), json!({ "antiShield": true })),
        (MAIL, "Mail", "legendary", 3000, json!({ "ap": 80, "armor": 50 }), json!({})),
        (CLOAK, "Cloak", "legendary", 3000, json!({ "ap": 80, "mr": 50 }), json!({})),
        (GROWER, "Grower", "legendary", 3000, json!({ "ap": 80 }), json!({})),
        (TOME, "Tome", "component", 2250, json!({ "ap": 20 }), json!({})),
        (TEAR, "Tear", "component", 400, json!({}), json!({})),
        (BOOTS, "Boots", "component", 300, json!({}), json!({})),
        (SWIFT, "Swift", "boots", 1100, json!({}), json!({})),
        (STEEL, "Steel", "boots", 1100, json!({ "armor": 25 }), json!({})),
        (RING, "Ring", "starter", 400, json!({}), json!({})),
        (2003, "Potion", "consumable", 50, json!({}), json!({})),
    ];
    let start = json!({ "runes": [101, 102, 103, 104, 201, 202], "shards": [5008, 5008, 5001], "spells": [4, 14],
        "skills": "QWEQQRQWQWRWWEEREE", "start": RING, "boots": [[SWIFT, 60], [STEEL, 30]], "bootsAfter": 1,
        "first": first, "later": later });
    let champions = champions.map(champion);
    let lanes: serde_json::Map<String, Value> = champions
        .iter()
        .map(|one| (one["id"].as_str().unwrap().to_string(), json!({ (one["positions"][0].as_str().unwrap()): start })))
        .collect();
    let rune = |id: u32| json!({ "id": id, "key": "", "nameEn": "", "icon": "" });
    let tree = |id: u32, runes: Vec<Value>| json!({ "id": id, "key": "", "nameEn": "", "icon": "", "slots": [runes] });
    let runes = json!({ "trees": [tree(100, (101..105).map(rune).collect()), tree(200, (201..203).map(rune).collect())],
        "shards": [{ "id": 5008, "icon": "" }, { "id": 5001, "icon": "" }] });
    // 100 gold of a matchup is 1 win in 100; Killer makes 200 more than usual against Me.
    let matchups = json!({ "physical": [-2.0, 0.5], "magic": [-0.1, 0.5], "lanes": { "MIDDLE": {
        "matches": { "Killer": 900, "Me": 500, "Witch": 700, "Archer": 30 }, "worth": [1.0, 0.2],
        "met": { "Killer": { "Me": [300, 200, 50], "Witch": [300, -40, 50] } } } } });
    vec![
        ("champions.json", json!(champions)), ("items.json", json!(items.map(item))), ("runes.json", runes), ("summoners.json", json!([])),
        ("lanes.json", json!(lanes)), ("matchups.json", matchups),
    ]
}

pub fn db(first: &[(u32, f64)], later: &[(u32, f64)]) -> Db {
    let files = files(first, later);
    Db::read(|name| files.iter().find(|(file, _)| *file == name).map(|(_, value)| value.to_string()))
}

pub fn seat(champion: &str) -> Seat {
    Seat { champion: champion.into(), ..Seat::default() }
}

/// Me in the middle lane against these.
pub fn against(enemies: &[&str]) -> Match {
    let me = Seat { lane: Some("MIDDLE".into()), ..seat("Me") };
    Match { me, enemies: enemies.iter().map(|id| seat(id)).collect(), ..Match::default() }
}
