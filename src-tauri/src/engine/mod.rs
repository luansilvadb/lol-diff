//! The recommendation engine over the database on screen: the base is read once, when the windows
//! take it, and every answer says which base it was worked out with.

mod history;
mod load;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex, PoisonError};

use ::engine::screens::Answered;
use ::engine::{finished_boots, Db, EngineError};

use crate::database::{GameData, Shown};
use crate::error::{Error, Result};

struct Loaded {
    release: u32,
    revision: u32,
    db: Db,
}

/// What the engine works over, kept between requests: the database and the saved matches.
#[derive(Default)]
pub struct EngineHost {
    base: Mutex<Option<Arc<Loaded>>>,
    pub history: history::SavedHistory,
}

impl EngineHost {
    // Held while reading, so whoever asks meanwhile gets the same base, read once.
    fn loaded(&self, shown: &Shown) -> Result<Arc<Loaded>> {
        let mut kept = self.base.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(loaded) = kept.as_ref().filter(|l| l.release == shown.release && l.revision == shown.revision) {
            return Ok(loaded.clone());
        }
        let (release, revision) = (shown.release, shown.revision);
        let loaded = Arc::new(Loaded { release, revision, db: load::load(shown)? });
        *kept = Some(loaded.clone());
        Ok(loaded)
    }

    /// Asks over the base on screen. Whoever asks is told even of a panic, or the screen would wait
    /// for ever.
    pub fn ask<T>(
        &self, data: &GameData, answer: impl FnOnce(&Db) -> std::result::Result<T, EngineError>,
    ) -> Result<Answered<T>> {
        let loaded = self.loaded(&data.shown().ok_or(Error::NoDatabase("there is none yet"))?)?;
        let answer = catch_unwind(AssertUnwindSafe(|| answer(&loaded.db))).map_err(|_| Error::NoAnswer)??;
        Ok(Answered { release: loaded.release, revision: loaded.revision, answer })
    }

    /// The finished boots of a base, which go to the windows with it. None for a broken base:
    /// the screens then say so when they ask.
    pub fn finished_boots(&self, shown: &Shown) -> Vec<u32> {
        self.loaded(shown).map(|loaded| finished_boots(&loaded.db)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
