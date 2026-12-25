//! The champion page: who the champion is strong and weak against, and the build asked for.

use serde::{Deserialize, Serialize};

use super::client_pages::ReadPages;
use super::kit::{lane_kit, KitAnswer};
use crate::counters::Matchups;
use crate::plan::Plan;
use crate::{champion_matchups, BuildRequest, Db, EngineError, Field, Overrides};

#[derive(Debug, Deserialize)]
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
    #[cfg_attr(test, ts(type = "Record<string, string[]>"))]
    pub overrides: Overrides,
    #[serde(default)]
    #[cfg_attr(test, ts(type = "Record<string, ClientPage[]> | null"))]
    pub pages: ReadPages,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct ChampionAnswer {
    pub matchups: Matchups,
    #[serde(flatten)]
    pub setup: KitAnswer,
}

pub fn champion_page(db: &Db, request: &ChampionRequest, plan: Option<&Plan>) -> Result<ChampionAnswer, EngineError> {
    let build = BuildRequest {
        champion_id: request.champion_id.clone(),
        enemy_id: Field::from(request.enemy_id.clone()),
        enemy_ids: Field::Value(request.enemy_ids.iter().cloned().map(Some).collect()),
        role: Field::from(request.role.clone()),
        ..BuildRequest::default()
    };
    Ok(ChampionAnswer {
        matchups: champion_matchups(db, &request.champion_id, &request.overrides)?,
        setup: lane_kit(db, &build, &request.pages, plan),
    })
}
