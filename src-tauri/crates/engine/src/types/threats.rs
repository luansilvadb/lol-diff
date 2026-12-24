//! Share (0–1) of the enemy team with each kind of threat, weighted by how fed each enemy is.

use serde::{Deserialize, Serialize};

/// In a match: the average enemy's stats from champion, level and items.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Defence {
    pub armor: f64,
    pub mr: f64,
    pub hp: f64,
}

/// Share of the enemies who bought armour / magic penetration, weighted by how fed they are.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Penetration {
    pub armor: f64,
    pub magic: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Threats {
    pub ad: f64,
    pub ap: f64,
    pub healing: f64,
    pub tanks: f64,
    #[serde(rename = "burstAD")]
    pub burst_ad: f64,
    #[serde(rename = "burstAP")]
    pub burst_ap: f64,
    pub cc: f64,
    pub auto_attack: f64,
    pub shields: f64,
    pub empty: bool,
    // Share of the enemies with Grievous Wounds on an item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anti_heal: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pen: Option<Penetration>,
    // Adjusted by what the enemies actually bought in a running match.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defence: Option<Defence>,
    // An ally already applies Grievous Wounds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ally_grievous: Option<bool>,
}
