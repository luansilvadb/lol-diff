//! A build for a screen.

use serde::Serialize;

use super::progress::{Progress, Worked};
use crate::builds::Setup;
use crate::plan::{put, Plan};
use crate::{Build, BuildRequest, Db, EngineError};

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct Kit {
    pub build: Build,
}

/// A kit, or why there is none: the rest of the screen still has its answer.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct KitAnswer {
    pub kit: Option<Kit>,
    #[cfg_attr(test, ts(type = "string | null"))]
    pub kit_error: Option<EngineError>,
    pub items: Worked,
}

impl KitAnswer {
    /// Nothing was asked for, so nothing is on the way either.
    pub fn nothing() -> Self {
        KitAnswer { items: Worked { progress: Progress::Whole, ..Worked::default() }, ..KitAnswer::default() }
    }
}

/// `plan`: what to bring and buy, as far as it is worked out.
pub fn lane_kit(db: &Db, request: &BuildRequest, plan: Option<&Plan>) -> KitAnswer {
    let answer = || -> Result<KitAnswer, EngineError> {
        let mut build = Setup::of(db, request)?.build();
        if let Some(plan) = plan {
            put(db, &mut build, plan, None)?;
        }
        Ok(KitAnswer { kit: Some(Kit { build }), kit_error: None, items: Worked::of(plan) })
    };
    answer().unwrap_or_else(|error| KitAnswer { kit_error: Some(error), ..KitAnswer::nothing() })
}
