//! Sheets made up for a database: everyone only attacks, and an item is its stats. Plain JSON in and
//! out, because the tests of the robot make theirs from it too.

use serde_json::{json, Map, Value};

const STATS: [(&str, &str, f64); 9] = [
    ("ad", "AttackDamage", 1.0), ("ap", "AbilityPower", 1.0), ("hp", "Health", 1.0), ("armor", "Armor", 1.0),
    ("mr", "MagicResist", 1.0), ("as", "AttackSpeed", 0.01), ("crit", "CritChance", 0.01), ("haste", "AbilityHaste", 1.0),
    ("ms", "MoveSpeed", 1.0),
];

fn stats(item: &Value) -> Value {
    let given = STATS.iter().filter_map(|(stat, name, unit)| {
        let amount = item["features"]["stats"][stat].as_f64().filter(|amount| *amount != 0.0)?;
        Some((name.to_string(), json!(amount * unit)))
    });
    Value::Object(given.collect::<Map<_, _>>())
}

pub fn gear(items: &[Value]) -> Value {
    let items = items.iter().map(|item| {
        let category = match item["category"].as_str().unwrap() {
            "boots-upgrade" => "BootsUpgrade".to_string(),
            other => other[..1].to_uppercase() + &other[1..],
        };
        let price = |part: &str| item["gold"][part].as_f64().unwrap_or_default() as u32;
        let boots = category.starts_with("Boots") || item["id"] == 1001;
        let limits = if boots { json!([{ "group": "Boots", "max": 1 }]) } else { json!([]) };
        json!({ "id": item["id"], "name": item["nameEn"], "category": category, "price": price("total"),
            "combine": price("base"), "from": item["from"], "into": item["into"], "limits": limits, "stats": stats(item),
            "pieces": [] })
    });
    json!({ "patch": "1.1", "items": items.collect::<Vec<_>>(), "runes": [], "shards": [], "spells": [] })
}

pub fn kits(champions: &[Value]) -> Value {
    let kit = |champion: &Value| {
        let ranged = champion["attackType"] == "RANGED";
        let key = champion["id"].as_str().unwrap().to_lowercase();
        let attack = json!({ "range": if ranged { 550 } else { 150 }, "ranged": ranged, "windup": 0.2, "base_attack_speed": 0.65,
            "attack_speed_ratio": 0.65, "attack_speed_per_level": 0.02, "missile_speed": null });
        (key.clone(), json!({ "champion": key, "abilities": [], "attack": attack }))
    };
    Value::Object(champions.iter().map(kit).collect())
}

/// The ids of these items, in this order, without those `items` lacks.
pub fn named(items: &[Value], names: &[&str]) -> Vec<Value> {
    let id = |name: &&str| items.iter().find(|item| item["nameEn"] == **name).map(|item| item["id"].clone());
    names.iter().filter_map(id).collect()
}
