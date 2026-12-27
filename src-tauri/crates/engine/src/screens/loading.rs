//! The loading screen: who the player faces in lane.

use serde::{Deserialize, Serialize};

use crate::{Db, EngineError, Field};

/// Somebody in the match, as the client names them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, ts(rename = "SeatPick"))]
pub struct Pick {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<String>", optional = nullable))]
    pub champion_id: Field<String>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<String>", optional = nullable))]
    pub role: Field<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct TeamQuery {
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<Pick>", optional = nullable))]
    pub me: Field<Pick>,
    #[serde(default, skip_serializing_if = "Field::is_absent")]
    #[cfg_attr(test, ts(as = "Option<Vec<Option<Pick>>>", optional = nullable))]
    pub enemies: Field<Vec<Option<Pick>>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LoadingRequest {
    pub team: TeamQuery,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct LoadingAnswer {
    // Which of the enemies holds the player's lane, as an index into the request's list.
    pub opponent: Option<usize>,
}

// The lane is the one the client gave: nobody is guessed into it, and without the player's there
// is no opponent.
fn lane_opponent(team: &TeamQuery) -> Option<usize> {
    let role = team.me.value().and_then(|me| me.role.value()).filter(|role| !role.is_empty())?;
    team.enemies.value()?.iter().position(|seat| seat.as_ref().and_then(|seat| seat.role.value()) == Some(role))
}

// The app asks every screen the same way: over its database, and ready to be refused.
pub fn loading(_: &Db, request: &LoadingRequest) -> Result<LoadingAnswer, EngineError> {
    Ok(LoadingAnswer { opponent: lane_opponent(&request.team) })
}
