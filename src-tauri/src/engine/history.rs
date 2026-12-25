//! The saved matches the windows uploaded last, for the requests that name their version.

use std::sync::{Arc, Mutex, PoisonError};

use ::engine::screens::History;

use crate::error::{Error, Result};

#[derive(Default)]
pub struct SavedHistory(Mutex<(u32, Arc<History>)>);

impl SavedHistory {
    /// Keeps an upload in place of the one before and answers its version.
    pub fn keep(&self, entries: History) -> u32 {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *kept = (kept.0 + 1, Arc::new(entries));
        kept.0
    }

    /// The matches of a version (0: none). An upload that replaced it refuses the request rather
    /// than answer it over other matches.
    pub fn of(&self, version: u32) -> Result<Arc<History>> {
        if version == 0 {
            return Ok(Arc::default());
        }
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (kept.0 == version).then(|| kept.1.clone()).ok_or(Error::StaleHistory)
    }
}
