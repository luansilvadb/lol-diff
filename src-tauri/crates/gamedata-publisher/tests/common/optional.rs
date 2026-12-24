//! The optional data of the database: what the fork says of the champions, the pick rates of the
//! game and the effects of the items. The fake world starts without; `add_optional_data` gives
//! every champion and item all of it.

use serde_json::{json, Map, Value};

use super::{no_rates, World};

impl World {
    pub fn add_optional_data(&mut self) {
        let damage = json!({ "attribute": "Magic Damage", "modifiers": [{ "values": [60], "units": ["% AP"] }] });
        let ability = json!([{ "effects": [{ "description": "Deals damage.", "leveling": [damage] }] }]);
        let champion = json!({ "resource": "MANA", "roles": ["BURST"],
            "positions": ["MIDDLE", "TOP"], "abilities": { "Q": ability } });
        let each = |ids: Vec<String>, value: &Value| -> Value {
            Value::Object(ids.into_iter().map(|id| (id, value.clone())).collect::<Map<_, _>>())
        };
        let keys: Vec<String> = self.champions.values().map(|c| c["key"].as_str().unwrap().to_string()).collect();
        let mut rates = no_rates();
        rates["TOP"] = each(keys.clone(), &json!(0.02));
        rates["MIDDLE"] = each(keys, &json!(0.08));
        self.game.rates = rates;
        self.game.effects = true;
        self.fork = each(self.champions.keys().cloned().collect(), &champion);
    }
}
