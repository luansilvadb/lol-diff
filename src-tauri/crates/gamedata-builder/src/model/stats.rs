//! Where each base stat and shop score lives in a champion record, and the only place that names
//! those fields. Some are written as the hash of their name, so both are accepted.
//!
//! The game leaves out a value equal to its default. A field that carries one for every champion
//! and is missing is an error; one that may be left out is read as that default, and `champions`
//! refuses the files when too many champions lack it, as after a rename.

use gamedata::OrderedMap;
use serde::de::Error as _;
use serde_json::Value;

#[derive(Clone, Copy)]
enum Place {
    Record,
    /// `primaryAbilityResource`: mana, energy or whatever the champion spends.
    Resource,
    /// `characterToolData`.
    Tool,
}

struct Field {
    name: &'static str,
    place: Place,
    keys: &'static [&'static str],
    /// What the game leaves out; None when every champion must have the field.
    default: Option<f64>,
    /// The database's unit against the game's: regeneration is per 5 seconds, not per second.
    scale: f64,
}

const fn field(name: &'static str, place: Place, keys: &'static [&'static str], default: Option<f64>) -> Field {
    Field { name, place, keys, default, scale: 1.0 }
}

const fn per_5(name: &'static str, place: Place, keys: &'static [&'static str], default: f64) -> Field {
    Field { name, place, keys, default: Some(default), scale: 5.0 }
}

use Place::{Record, Resource, Tool};

/// In the order the database lists them.
const STATS: [Field; 18] = [
    field("hp", Record, &["baseHPModifiable"], None),
    field("hpperlevel", Record, &["hpPerLevelModifiable"], None),
    field("mp", Resource, &["arBaseModifiable", "{726ee5cd}"], Some(100.0)),
    field("mpperlevel", Resource, &["arPerLevelModifiable", "{6216bf7b}"], Some(0.0)),
    field("movespeed", Record, &["baseMoveSpeedModifiable"], None),
    field("armor", Record, &["baseArmorModifiable"], None),
    field("armorperlevel", Record, &["armorPerLevelModifiable"], Some(0.0)),
    field("spellblock", Record, &["baseMR"], None),
    field("spellblockperlevel", Record, &["mrPerLevel"], None),
    field("attackrange", Record, &["attackRangeModifiable"], None),
    per_5("hpregen", Record, &["baseStaticHPRegenModifiable"], 1.0),
    per_5("hpregenperlevel", Record, &["hpRegenPerLevelModifiable"], 0.0),
    per_5("mpregen", Resource, &["arBaseStaticRegenModifiable", "{c4ab3550}"], 0.0),
    per_5("mpregenperlevel", Resource, &["arRegenPerLevelModifiable", "{3a509002}"], 0.0),
    field("attackdamage", Record, &["baseDamageModifiable"], None),
    field("attackdamageperlevel", Record, &["damagePerLevelModifiable"], Some(0.0)),
    field("attackspeedperlevel", Record, &["attackSpeedPerLevelModifiable"], Some(0.0)),
    field("attackspeed", Record, &["attackSpeedModifiable"], None),
];

/// No champion has base critical strike chance and the records have no field for it.
const CRIT_BEFORE: &str = "attackdamage";

const INFO: [Field; 4] = [
    field("attack", Tool, &["attackRank"], Some(0.0)),
    field("defense", Tool, &["defenseRank"], Some(0.0)),
    field("magic", Tool, &["magicRank"], Some(0.0)),
    field("difficulty", Tool, &["difficultyRank"], Some(0.0)),
];

pub(super) struct Numbers {
    pub stats: OrderedMap<f64>,
    pub info: OrderedMap<f64>,
    /// The fields read as their default.
    pub absent: Vec<&'static str>,
}

// The game holds f32: the shortest digits of that are the number it means.
fn short(value: f64) -> f64 {
    (value as f32).to_string().parse().unwrap_or(value)
}

fn read(field: &Field, root: &Value, absent: &mut Vec<&'static str>) -> serde_json::Result<f64> {
    let holder = match field.place {
        Record => Some(root),
        Resource => root.get("primaryAbilityResource"),
        Tool => root.get("characterToolData"),
    };
    let found = holder.and_then(|holder| field.keys.iter().find_map(|key| holder.get(*key)));
    let Some(found) = found else {
        let missing = || serde_json::Error::custom(format!("the record has no field {}", field.keys[0]));
        absent.push(field.name);
        return field.default.map(|default| default * field.scale).ok_or_else(missing);
    };
    // A modifiable value wraps the number; the scores are bare.
    let number = found.get("baseValue").unwrap_or(found).as_f64();
    let number = number.ok_or_else(|| serde_json::Error::custom(format!("field {} is not a number", field.keys[0])))?;
    Ok((short(number) * field.scale * 1e6).round() / 1e6)
}

pub(super) fn numbers(root: &Value) -> serde_json::Result<Numbers> {
    let mut absent = Vec::new();
    let mut stats = OrderedMap::new();
    for field in &STATS {
        if field.name == CRIT_BEFORE {
            stats.insert("crit".into(), 0.0);
            stats.insert("critperlevel".into(), 0.0);
        }
        stats.insert(field.name.into(), read(field, root, &mut absent)?);
    }
    let mut info = OrderedMap::new();
    for field in &INFO {
        info.insert(field.name.into(), read(field, root, &mut absent)?);
    }
    Ok(Numbers { stats, info, absent })
}
