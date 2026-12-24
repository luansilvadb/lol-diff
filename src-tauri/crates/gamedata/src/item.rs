//! One item of items.json.

use serde::{Deserialize, Serialize};

use crate::OrderedMap;

/// A value of an item's `gold` object, which is copied whole from Data Dragon: amounts (base,
/// total, sell) and the `purchasable` flag.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GoldValue {
    Flag(bool),
    Amount(f64),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ItemFeatures {
    #[cfg_attr(test, ts(type = "Record<string, number>"))]
    pub stats: OrderedMap<f64>,
    #[cfg_attr(test, ts(type = "Record<string, boolean>"))]
    pub flags: OrderedMap<bool>,
    pub passives: Vec<String>,
    /// Numbers of the effects, read from their full texts: onHit (damage per attack), spellblade
    /// (% base AD), targetHp (% of the target's health), amp (% increased damage), armorShred /
    /// mrShred / penPct (%), apMult (%).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional, type = "Record<string, number>"))]
    pub values: Option<OrderedMap<f64>>,
}

/// One passive or active of an item in full, with its numbers (English, from Meraki Analytics).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ItemEffectText {
    pub name: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub active: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: u32,
    pub name_en: String,
    #[cfg_attr(test, ts(type = "{ base: number; total: number; sell: number; purchasable?: boolean }"))]
    pub gold: OrderedMap<GoldValue>,
    pub tags: Vec<String>,
    pub from: Vec<u32>,
    pub into: Vec<u32>,
    pub category: String,
    pub features: ItemFeatures,
    /// Missing for items Meraki does not list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub effects: Option<Vec<ItemEffectText>>,
    pub icon: String,
}
