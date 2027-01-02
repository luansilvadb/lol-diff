//! A build for a screen.

use serde::Serialize;

use crate::builds::{build_of, Match};
use crate::{Build, Db, EngineError};

/// A build, or why there is none: the rest of the screen still has its answer.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct KitAnswer {
    pub build: Option<Build>,
    #[cfg_attr(test, ts(type = "string | null"))]
    pub build_error: Option<EngineError>,
}

pub(super) fn kit(db: &Db, game: &Match) -> KitAnswer {
    match build_of(db, game, None) {
        Ok(build) => KitAnswer { build: Some(build), build_error: None },
        Err(error) => KitAnswer { build: None, build_error: Some(error) },
    }
}
