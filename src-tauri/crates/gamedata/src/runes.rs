//! runes.json and summoners.json.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct Rune {
    pub id: u32,
    pub key: String,
    pub name_en: String,
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct RuneTree {
    pub id: u32,
    pub key: String,
    pub name_en: String,
    pub icon: String,
    pub slots: Vec<Vec<Rune>>,
}

/// A stat shard, which Data Dragon does not list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Shard {
    pub id: u32,
    pub icon: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct RuneData {
    pub trees: Vec<RuneTree>,
    pub shards: Vec<Shard>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SummonerSpell {
    pub id: u32,
    pub key: String,
    pub name_en: String,
    pub cooldown: String,
    pub icon: String,
}
