//! A recommended build and the next purchase towards it.

use serde::{Deserialize, Deserializer, Serialize};

use super::{BuildClass, ItemStyle, RecommendedRunes, SkillOrder, Spells, TextKey};
use crate::Field;

// A gold amount the database lacks is NaN, which JSON writes as null.
fn gold<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    Option::<f64>::deserialize(deserializer).map(|value| value.unwrap_or(f64::NAN))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Starter {
    pub id: u32,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Boots {
    pub id: u32,
    pub upgrade: Option<u32>,
    // Of the old item engine: goes away with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(skip))]
    pub reason: Option<String>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub reasons: Vec<TextKey>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct BuildItem {
    pub id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub stats: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub owned: Option<bool>,
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub reasons: Vec<TextKey>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Purchase {
    pub id: u32,
    #[serde(deserialize_with = "gold")]
    pub cost: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Part {
    pub id: u32,
    pub owned: bool,
    #[serde(deserialize_with = "gold")]
    pub cost: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct NextPurchase {
    pub id: u32,
    #[serde(deserialize_with = "gold")]
    pub cost: f64,
    pub buy: Option<Purchase>,
    pub parts: Vec<Part>,
    // Why this item, the strongest reason first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional, type = "TextKey[]"))]
    pub reasons: Option<Vec<TextKey>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Build {
    pub champion_id: String,
    pub enemy_id: Option<String>,
    // Absent for a champion without a position when the request names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(type = "Role"))]
    pub role: Option<String>,
    pub cls: BuildClass,
    // The style the items were picked for (the class unless the kit says otherwise).
    pub style: ItemStyle,
    #[cfg_attr(test, ts(type = "TextKey[]"))]
    pub threats: Vec<TextKey>,
    pub starters: Vec<Starter>,
    pub boots: Option<Boots>,
    pub core: Vec<BuildItem>,
    // What comes after the core.
    #[serde(default)]
    pub later: Vec<BuildItem>,
    pub situational: Vec<BuildItem>,
    pub full: Vec<u32>,
    pub order: Vec<u32>,
    pub runes: Option<RecommendedRunes>,
    pub spells: Spells,
    pub skills: SkillOrder,
    // Absent outside a match, null when there is nothing left to buy.
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<NextPurchase>", optional = nullable))]
    pub next: Field<NextPurchase>,
}
