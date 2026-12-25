//! A running match as a screen sends it: what the player, the allies and the enemies show.

use serde::Deserialize;

use super::client_pages::ReadPages;
use crate::{Db, EnemyScore, HiddenBoots, ItemIds, JsMap};

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MatchMe {
    #[serde(default)]
    pub champion_id: Option<String>,
    pub name: String,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Role | null"))]
    pub position: Option<String>,
    #[cfg_attr(test, ts(type = "number[]"))]
    pub items: ItemIds,
    pub level: f64,
    // Current gold: what the suggestions can afford.
    pub gold: f64,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, number> | null"))]
    pub abilities: Option<JsMap<Option<f64>>>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "HiddenBoots | null"))]
    pub hidden_boots: Option<HiddenBoots>,
    // The keystone the player took.
    #[serde(default)]
    pub keystone: Option<f64>,
    // The whole page, the keystone first and the shards last; empty when the game does not tell.
    #[serde(default)]
    #[cfg_attr(test, ts(type = "number[]"))]
    pub runes: ItemIds,
    #[serde(default)]
    pub spells: Vec<Option<f64>>,
    // Dead is on the way to the shop.
    #[serde(default)]
    pub dead: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MatchAlly {
    #[serde(default)]
    pub champion_id: Option<String>,
    pub name: String,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Role | null"))]
    pub position: Option<String>,
    #[cfg_attr(test, ts(type = "number[]"))]
    pub items: ItemIds,
    #[serde(default)]
    pub level: Option<f64>,
    #[serde(default)]
    pub keystone: Option<f64>,
    #[serde(default)]
    pub spells: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MatchEnemy {
    #[serde(default)]
    pub champion_id: Option<String>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Role | null"))]
    pub position: Option<String>,
    #[cfg_attr(test, ts(type = "number[]"))]
    pub items: ItemIds,
    #[serde(default)]
    pub level: Option<f64>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Scores | null"))]
    pub scores: Option<EnemyScore>,
    #[serde(default)]
    pub keystone: Option<f64>,
    #[serde(default)]
    pub spells: Vec<Option<f64>>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct MatchRequest {
    pub me: MatchMe,
    pub allies: Vec<MatchAlly>,
    pub enemies: Vec<MatchEnemy>,
    // The gold the build was last worked out with: the screens keep a build while the gold moves
    // within a bucket.
    pub build_gold: f64,
    // Minutes played.
    pub minute: f64,
    // Of both sides.
    #[serde(default)]
    pub towers_down: Option<f64>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, ClientPage[]> | null"))]
    pub pages: ReadPages,
}

impl MatchRequest {
    /// The position the client assigned, else the champion's most played one.
    pub fn my_role(&self, db: &Db) -> Option<String> {
        let me = &self.me;
        if let Some(position) = me.position.as_ref().filter(|position| !position.is_empty()) {
            return Some(position.clone());
        }
        match me.champion_id.as_deref().and_then(|id| db.champion(id)) {
            Some(champion) => champion.positions.first().cloned(),
            None => Some("MIDDLE".to_string()),
        }
    }
}
