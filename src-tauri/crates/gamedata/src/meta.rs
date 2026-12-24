//! meta.json and the language-independent files taken together.

use serde::{Deserialize, Serialize};

use crate::{Champion, Item, RuneData, SummonerSpell};

/// Fields older databases lack are optional.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct DbMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub schema: Option<u32>,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub languages: Option<Vec<String>>,
    pub built_at: String,
    pub champions: usize,
    pub items: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, ts(optional))]
    pub failures: Option<usize>,
}

/// The language-independent database files as stored on disk.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct RawDatabase {
    pub meta: Option<DbMeta>,
    pub champions: Vec<Champion>,
    pub items: Vec<Item>,
    pub runes: RuneData,
    pub summoners: Vec<SummonerSpell>,
}
