//! The champion page: who the champion is strong and weak against, and the build asked for.

use serde::{Deserialize, Serialize};

use super::asked::lane_match;
use super::kit::{kit, KitAnswer};
use crate::counters::Matchups;
use crate::{champion_matchups, Db};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ChampionRequest {
    pub champion_id: String,
    #[serde(default)]
    pub enemy_id: Option<String>,
    #[serde(default)]
    pub enemy_ids: Vec<String>,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Role | null"))]
    pub role: Option<String>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ChampionAnswer {
    pub matchups: Matchups,
    #[serde(flatten)]
    pub setup: KitAnswer,
}

pub fn champion_page(db: &Db, request: &ChampionRequest) -> ChampionAnswer {
    ChampionAnswer {
        matchups: champion_matchups(db, &request.champion_id, request.role.as_deref()),
        setup: kit(db, &lane_match(db, request)),
    }
}
