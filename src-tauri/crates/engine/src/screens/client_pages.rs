//! The rune pages the League client recommends. A build took the closest of them when its own came
//! from rules; now it has one chosen for the match, and nobody reads these: they are here only
//! while the data robot still names them in what it asks.

use serde::{Deserialize, Serialize};

use crate::JsMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ClientPage {}

/// By role; null without a client.
pub type ReadPages = Option<JsMap<Option<Vec<ClientPage>>>>;
