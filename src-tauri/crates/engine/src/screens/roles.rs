//! The lanes of the teams of a champion select, for the client watcher.

use serde::{Deserialize, Serialize};

use crate::roles::RolePick;
use crate::{infer_roles, Db, JsMap};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct RolesRequest {
    pub teams: Vec<Vec<RolePick>>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct RolesAnswer {
    // Per team, in the order asked: the role of each cell.
    #[cfg_attr(test, ts(type = "Record<number, Role>[]"))]
    pub teams: Vec<JsMap<String>>,
}

pub fn roles(db: &Db, request: &RolesRequest) -> RolesAnswer {
    RolesAnswer { teams: request.teams.iter().map(|team| infer_roles(db, team)).collect() }
}
