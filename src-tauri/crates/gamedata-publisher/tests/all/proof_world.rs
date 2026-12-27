//! A database small enough to read in a test: one champion and one item, as the proof sees them.

use gamedata::{Champion, DbTexts, Item, RuneData};
use gamedata_publisher::proof::{Base, Parts, Words};
use serde_json::{json, Value};

pub const Q_WORDS: &str = "Deals magic damage, stuns the target and heals Probe.";

pub struct World {
    pub champions: Vec<Champion>,
    pub items: Vec<Item>,
    pub runes: RuneData,
    pub english: DbTexts,
    pub kits: Value,
    pub gear: Value,
    pub words: Words,
}

pub fn hit(kind: &str) -> Value {
    json!({ "kind": kind, "formula": { "t": [{ "c": [100.0] }] }, "timing": "Instant", "when": "Always",
            "count": 1.0, "on_hit": false, "crit": false, "source": kind })
}

fn key(slot: &str, hits: Vec<Value>, stuns: bool) -> Value {
    let stun = json!({ "kind": "Stun", "duration": { "t": [{ "c": [1.0] }] }, "strength": null, "conditional": false });
    let controls: Vec<Value> = stuns.then_some(stun).into_iter().collect();
    json!({ "slot": slot, "spell": format!("Probe{slot}"), "ranks": 5, "cooldown": [8.0], "resource": "None",
            "cast_time": 0.25, "range": 600.0, "missile_speed": null, "target": "Single",
            "hits": hits, "controls": controls })
}

/// A sheet that keeps every promise of the words.
pub fn kit(champion: &str) -> Value {
    let attack = json!({ "range": 550.0, "ranged": true, "windup": 0.2, "base_attack_speed": 0.65,
                         "attack_speed_ratio": 0.65, "attack_speed_per_level": 0.02, "missile_speed": 2000.0 });
    let other = |slot| key(slot, vec![hit("Magic")], false);
    let passive = key("P", Vec::new(), false);
    let q = key("Q", vec![hit("Magic"), hit("Heal")], true);
    json!({ "champion": champion, "attack": attack, "abilities": [passive, q, other("W"), other("E"), other("R")] })
}

fn champion(id: &str) -> Champion {
    serde_json::from_value(json!({
        "id": id, "key": 1, "tags": ["Mage"], "resource": "Mana", "info": {},
        "stats": { "hp": 600.0, "attackdamage": 55.0, "armor": 30.0, "attackspeed": 0.65, "attackrange": 550.0 },
        "positions": ["MIDDLE"], "positionRates": null, "archetypes": [], "attackType": "Ranged",
        "damageType": "AP", "ratings": {}, "passiveIcon": "", "spells": [], "traits": {}, "icon": ""
    }))
    .unwrap()
}

pub fn texts_of(id: &str) -> Value {
    let spell = |words: &str| json!({ "name": "Spell", "description": words, "costType": "" });
    let plain = "Deals magic damage.";
    json!({ "name": id, "title": "", "blurb": "", "allytips": [], "enemytips": [],
            "passive": { "name": "Passive", "description": "Nothing to speak of." },
            "spells": [spell(Q_WORDS), spell(plain), spell(plain), spell(plain)] })
}

pub fn piece(name: &str, effect: Value) -> Value {
    json!({ "name": name, "trigger": "Attack", "on": "Target", "effects": [effect] })
}

pub fn item_sheet() -> Value {
    json!({ "id": 9001, "name": "Probe Blade", "category": "Legendary", "price": 3000, "combine": 800,
            "from": [], "into": [], "limits": [], "stats": { "AttackDamage": 40.0 },
            "pieces": [piece("Slay", json!({ "Hit": hit("Magic") }))] })
}

impl World {
    pub fn new() -> Self {
        let item = json!({ "id": 9001, "nameEn": "Probe Blade", "gold": { "total": 3000.0 }, "tags": [],
                           "from": [], "into": [], "category": "Legendary",
                           "features": { "stats": {}, "flags": {}, "passives": [] }, "icon": "" });
        let text = json!({ "name": "Probe Blade", "plaintext": "", "description": "",
                           "effects": [{ "name": "Slay", "text": "Attacks deal magic damage." }] });
        let english = json!({ "champions": { "Probe": texts_of("Probe") }, "items": { "9001": text },
                              "runes": {}, "summoners": {} });
        Self {
            champions: vec![champion("Probe")],
            items: vec![serde_json::from_value(item).unwrap()],
            runes: serde_json::from_value(json!({ "trees": [], "shards": [] })).unwrap(),
            english: serde_json::from_value(english).unwrap(),
            kits: json!({ "probe": kit("probe") }),
            gear: json!({ "patch": "1.1", "items": [item_sheet()], "runes": [], "shards": [], "spells": [] }),
            words: Words::new(),
        }
    }

    pub fn add_champion(&mut self, id: &str) {
        self.champions.push(champion(id));
        self.english.champions.insert(id.to_string(), serde_json::from_value(texts_of(id)).unwrap());
        self.kits[id.to_lowercase()] = kit(&id.to_lowercase());
    }

    /// A rune in a tree that has a number of its own, its effect healing.
    pub fn add_rune(&mut self) {
        let text = json!({ "name": "Second Breath", "description": "Heals you after damage." });
        self.english.runes.insert(8001, serde_json::from_value(text).unwrap());
        let rune = json!({ "id": 8001, "key": "Breath", "nameEn": "Second Breath", "icon": "" });
        let tree = json!({ "id": 8000, "key": "Tree", "nameEn": "Tree", "icon": "", "slots": [[rune]] });
        self.runes.trees.push(serde_json::from_value(tree).unwrap());
        let sheet = json!({ "id": 8001, "name": "Second Breath", "tree": 8000, "row": 0,
                            "pieces": [piece("Second Breath", json!({ "Hit": hit("Heal") }))] });
        self.gear["runes"] = json!([sheet]);
    }

    pub fn q(&mut self, champion: &str) -> &mut Value {
        &mut self.kits[champion]["abilities"][1]
    }

    pub fn base(&self) -> Base<'_> {
        let (champions, items, runes) = (&self.champions, &self.items, &self.runes);
        let parts = Parts { champions, items, runes, english: &self.english, kits: &self.kits, gear: &self.gear };
        Base::new(parts, &self.words)
    }
}
