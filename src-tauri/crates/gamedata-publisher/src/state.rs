//! What one run leaves for the next, in `robot/v<SCHEMA>/state.json` of the site.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct State {
    /// The sources and the code of the last database that was judged: with the same ones there is
    /// nothing to build.
    pub judged: Option<String>,
    /// Since when the sources have been down, in seconds since 1970.
    pub down_since: Option<u64>,
    /// The problem the owner was last told of, which is told once.
    pub problem: Option<String>,
    /// What entered lanes.json by itself and was told already.
    pub news: BTreeSet<String>,
}
