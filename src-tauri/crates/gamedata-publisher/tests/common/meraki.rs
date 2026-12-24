//! What Meraki says about the fake world. Empty by default; `add_meraki` gives every champion
//! and item all the optional data the database can carry.

use serde_json::{json, Map, Value};

use super::World;

#[derive(Clone)]
pub struct Meraki {
    pub champions: Value,
    pub rates: Value,
    pub items: Value,
}

impl Default for Meraki {
    fn default() -> Self {
        Self { champions: json!({}), rates: json!({ "data": {} }), items: json!({}) }
    }
}

impl World {
    pub fn add_meraki(&mut self) {
        let damage = json!({ "attribute": "Magic Damage", "modifiers": [{ "values": [60], "units": ["% AP"] }] });
        let ability = json!([{ "effects": [{ "description": "Deals damage.", "leveling": [damage] }] }]);
        let champion = json!({ "resource": "MANA", "roles": ["BURST"], "attackType": "RANGED",
            "positions": ["MIDDLE", "TOP"], "abilities": { "Q": ability } });
        let rates = json!({ "TOP": { "playRate": 2 }, "MIDDLE": { "playRate": 8 } });
        let item = json!({ "passives": [{ "name": "Amp", "effects": "Deal 10% increased damage." }] });
        let each = |ids: Vec<String>, value: &Value| -> Value {
            Value::Object(ids.into_iter().map(|id| (id, value.clone())).collect::<Map<_, _>>())
        };
        let keys = self.champions.values().map(|c| c["key"].as_str().unwrap().to_string()).collect();
        self.meraki = Meraki {
            champions: each(self.champions.keys().cloned().collect(), &champion),
            rates: json!({ "data": each(keys, &rates) }),
            items: each(self.items.keys().map(u32::to_string).collect(), &item),
        };
    }
}
