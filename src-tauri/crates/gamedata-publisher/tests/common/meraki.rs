//! What the Meraki fork (champions) and Meraki (items) say about the fake world. Empty by default;
//! `add_meraki` gives every champion and item all the optional data the database can carry, the
//! pick rates of the game included.

use serde_json::{json, Map, Value};

use super::{no_rates, World};

#[derive(Clone)]
pub struct Meraki {
    pub champions: Value,
    pub items: Value,
}

impl Default for Meraki {
    fn default() -> Self {
        Self { champions: json!({}), items: json!({}) }
    }
}

impl World {
    pub fn add_meraki(&mut self) {
        let damage = json!({ "attribute": "Magic Damage", "modifiers": [{ "values": [60], "units": ["% AP"] }] });
        let ability = json!([{ "effects": [{ "description": "Deals damage.", "leveling": [damage] }] }]);
        let champion = json!({ "resource": "MANA", "roles": ["BURST"],
            "positions": ["MIDDLE", "TOP"], "abilities": { "Q": ability } });
        let item = json!({ "passives": [{ "name": "Amp", "effects": "Deal 10% increased damage." }] });
        let each = |ids: Vec<String>, value: &Value| -> Value {
            Value::Object(ids.into_iter().map(|id| (id, value.clone())).collect::<Map<_, _>>())
        };
        let keys: Vec<String> = self.champions.values().map(|c| c["key"].as_str().unwrap().to_string()).collect();
        let mut rates = no_rates();
        rates["TOP"] = each(keys.clone(), &json!(0.02));
        rates["MIDDLE"] = each(keys, &json!(0.08));
        self.game.rates = rates;
        self.meraki = Meraki {
            champions: each(self.champions.keys().cloned().collect(), &champion),
            items: each(self.items.keys().map(u32::to_string).collect(), &item),
        };
    }
}
