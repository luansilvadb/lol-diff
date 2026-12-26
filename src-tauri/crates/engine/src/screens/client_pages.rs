//! The rune pages the League client recommends. A build took the closest of them when its own came
//! from rules; now it has one chosen for the match, and nobody reads these: they are here only
//! while `draft` and the data robot still name them in what they ask.

use serde::{Deserialize, Serialize};

use crate::JsMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ClientPage {}

/// By role; null without a client.
pub type ReadPages = Option<JsMap<Option<Vec<ClientPage>>>>;
