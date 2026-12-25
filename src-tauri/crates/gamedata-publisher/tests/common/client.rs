//! The fake world as the client's files tell it, and the fork's.

use gamedata_builder::source::FORK;
use serde_json::{json, Value};

use super::{client_url, World};

const ASSETS: &str = "/lol-game-data/assets/ASSETS";
/// The stat shards of the tree's last row.
const SHARDS: [u32; 7] = [5001, 5002, 5003, 5005, 5007, 5008, 5011];

// The champion's file without the profile, which the game's side of the world tells.
pub(super) fn champion_base(id: &str) -> Value {
    let spell = |key: &str| {
        json!({ "name": key, "description": "Deals damage.", "cost": "@Cost@ Mana",
            "cooldownCoefficients": [7, 7, 7, 7, 7], "costCoefficients": [60, 60, 60, 60, 60],
            "range": [900, 900, 900, 900, 900], "abilityIconPath": format!("{ASSETS}/spell/{id}{key}.png") })
    };
    json!({ "name": id, "title": "the Test", "shortBio": "A test.", "roles": ["mage"],
        "passive": { "name": "Passive", "description": "Heals.",
            "abilityIconPath": format!("{ASSETS}/passive/{id}P.png") },
        "spells": (["Q", "W", "E", "R"].map(spell)) })
}

fn item_entry(id: u32, item: &Value) -> Value {
    let listed = item["into"].as_array().into_iter().flatten();
    let into: Vec<u32> = listed.filter_map(|value| value.as_str()?.parse().ok()).collect();
    json!({ "id": id, "name": item["name"], "description": item["description"], "categories": item["tags"],
        "price": item["gold"]["base"], "priceTotal": item["gold"]["total"], "from": [], "to": into, "inStore": true,
        "requiredChampion": "", "requiredAlly": "", "iconPath": format!("{ASSETS}/item/{id}.png") })
}

fn perk(id: u32, name: &str, icon: &str) -> Value {
    json!({ "id": id, "name": name, "shortDesc": "Burst.",
        "iconPath": format!("/lol-game-data/assets/v1/perk-images/{icon}") })
}

fn runes() -> (Value, Value) {
    let mut perks = vec![perk(8112, "E", "E.png")];
    perks.extend(SHARDS.map(|id| perk(id, "Shard", &format!("StatMods/S{id}.png"))));
    let styles = json!({ "styles": [{ "id": 8100, "name": "Domination",
        "iconPath": "/lol-game-data/assets/v1/perk-images/D.png",
        "slots": [{ "type": "kKeyStone", "perks": [8112] }, { "type": "kStatMod", "perks": SHARDS }] }] });
    (Value::Array(perks), styles)
}

impl World {
    pub(super) fn client_files(&self) -> Vec<(String, String)> {
        let patch = self.patch();
        let summary: Vec<Value> = self
            .champions
            .iter()
            .map(|(id, champion)| {
                let key = champion["key"].as_str().unwrap();
                json!({ "id": key.parse::<u32>().map_or_else(|_| json!(key), |key| json!(key)), "alias": id })
            })
            .collect();
        let items: Vec<Value> = self.items.iter().map(|(id, item)| item_entry(*id, item)).collect();
        let (perks, styles) = runes();
        let spells = json!([{ "id": 4, "name": "Flash", "description": "Blink.", "cooldown": 300,
            "gameModes": ["CLASSIC"], "iconPath": "/lol-game-data/assets/DATA/SummonerFlash.png" }]);
        let mut files = vec![(client_url(patch, "default", "champion-summary.json"), Value::Array(summary))];
        for locale in ["default", "pt_br"] {
            let each = [
                ("items.json", Value::Array(items.clone())),
                ("perks.json", perks.clone()),
                ("perkstyles.json", styles.clone()),
                ("summoner-spells.json", spells.clone()),
            ];
            files.extend(each.map(|(name, value)| (client_url(patch, locale, name), value)));
        }
        files.push((format!("{FORK}/champions.json"), self.fork.clone()));
        files.into_iter().map(|(url, value)| (url, value.to_string())).collect()
    }
}
