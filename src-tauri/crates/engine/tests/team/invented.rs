//! Small invented champions: each rule is tested on just the traits it reads.

use engine::Db;
use gamedata::{Champion, RawDatabase};
use serde_json::{json, Value};

use crate::common::parse;

// A plain champion: middling ratings, no standout traits; `over` sets what a test is about.
pub fn champion(id: &str, over: Value) -> Champion {
    let mut base = json!({
        "id": id, "key": 0, "tags": [], "resource": "MANA", "info": {}, "stats": {}, "positions": ["TOP"],
        "positionRates": null, "archetypes": [], "attackType": "MELEE", "damageType": "AD",
        "ratings": { "damage": 2, "toughness": 2, "control": 2, "mobility": 2, "utility": 1, "difficulty": 2 },
        "passiveIcon": "", "spells": [], "icon": "",
        "traits": { "hardCC": 0, "longRange": 0, "heal": 0, "percentHp": 0, "trueDamage": 0,
            "untargetable": 0, "stealth": 0, "execute": 0 },
    });
    for (field, value) in over.as_object().expect("the fields to change") {
        match value.as_object() {
            Some(entries) => entries.iter().for_each(|(key, v)| base[field][key] = v.clone()),
            None => base[field] = value.clone(),
        }
    }
    parse(base)
}

pub fn db_of(champions: &[&Champion]) -> Db {
    let champions = champions.iter().map(|&c| c.clone()).collect();
    Db::new(RawDatabase { champions, ..RawDatabase::default() })
}

pub fn marksman() -> Champion {
    champion("Ash", json!({ "archetypes": ["MARKSMAN"], "attackType": "RANGED", "positions": ["BOTTOM"],
        "ratings": { "damage": 3, "toughness": 1 } }))
}

pub fn enchanter() -> Champion {
    champion("Lulu", json!({ "archetypes": ["ENCHANTER", "SUPPORT"], "attackType": "RANGED",
        "positions": ["SUPPORT"] }))
}

pub fn catcher() -> Champion {
    champion("Thresh", json!({ "archetypes": ["CATCHER", "SUPPORT", "TANK"], "attackType": "RANGED",
        "positions": ["SUPPORT"], "ratings": { "control": 3 } }))
}

pub fn cc_mage() -> Champion {
    champion("Lissandra", json!({ "archetypes": ["MAGE"], "attackType": "RANGED", "positions": ["MIDDLE"],
        "traits": { "hardCC": 2 } }))
}

pub fn jungler() -> Champion {
    champion("Vi", json!({ "archetypes": ["DIVER"], "positions": ["JUNGLE"] }))
}

pub fn plain() -> Champion {
    champion("Plain", json!({}))
}

pub fn tank() -> Champion {
    champion("Ornn", json!({ "archetypes": ["VANGUARD", "TANK"], "ratings": { "toughness": 3, "control": 3 } }))
}

pub fn diver() -> Champion {
    champion("Jarvan", json!({ "archetypes": ["DIVER"] }))
}

pub fn artillery() -> Champion {
    champion("Xerath", json!({ "archetypes": ["ARTILLERY", "MAGE"], "attackType": "RANGED", "damageType": "AP" }))
}

pub fn long_range() -> Champion {
    champion("Ezreal", json!({ "archetypes": ["MAGE"], "attackType": "RANGED", "traits": { "longRange": 2 } }))
}

pub fn assassin() -> Champion {
    champion("Zed", json!({ "archetypes": ["ASSASSIN"] }))
}
