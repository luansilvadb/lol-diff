//! The sheets: one per item, rune, shard and summoner spell.

use serde::{Deserialize, Serialize};

use super::{Growth, Piece, Stats, Utility};
use crate::kit::{Charges, Unresolved};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    #[default]
    Component,
    Starter,
    Consumable,
    Boots,
    BootsUpgrade,
    Epic,
    Legendary,
    Support,
    Jungle,
    Trinket,
    /// What another item turns into; never bought.
    Transformed,
}

/// At most `max` items of the group can be held at once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limit {
    pub group: String,
    pub max: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ItemSheet {
    pub id: u32,
    pub name: String,
    pub category: Category,
    /// The whole price in gold, components included.
    pub price: u32,
    /// What the recipe costs on top of the components.
    pub combine: u32,
    pub from: Vec<u32>,
    pub into: Vec<u32>,
    pub limits: Vec<Limit>,
    /// Only a champion that attacks from range can buy it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ranged_only: bool,
    pub stats: Stats,
    pub pieces: Vec<Piece>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub growth: Vec<Growth>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub utility: Vec<Utility>,
    /// What could not be worked out. Nothing is left as a silent zero.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<Unresolved>,
    /// Why the sheet should be looked at: read without a recipe of its own, or a doubt.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RuneSheet {
    pub id: u32,
    pub name: String,
    pub tree: u32,
    /// 0 is the keystones' row.
    pub row: u8,
    pub pieces: Vec<Piece>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub growth: Vec<Growth>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub utility: Vec<Utility>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<Unresolved>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShardSheet {
    pub id: u32,
    pub name: String,
    pub pieces: Vec<Piece>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<Unresolved>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SpellSheet {
    pub id: u32,
    /// The game's alias: "SummonerDot".
    pub key: String,
    pub name: String,
    pub cooldown: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charges: Option<Charges>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<f64>,
    pub pieces: Vec<Piece>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub utility: Vec<Utility>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<Unresolved>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review: Vec<String>,
}
