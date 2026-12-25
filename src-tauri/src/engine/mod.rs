//! The recommendation engine over the database on screen: the base is read when a screen first
//! asks and again when it changes, and every answer says which base it was worked out with.

mod history;
mod load;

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
    // Held while reading, so two screens asking at once read the base once.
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

    /// Asks over the base on screen.
    pub fn ask<T>(&self, data: &GameData, question: impl FnOnce(&Db) -> std::result::Result<T, EngineError>) -> Result<Answered<T>> {
        let shown = data.shown().ok_or(Error::NoDatabase("there is none yet"))?;
        let loaded = self.loaded(&shown)?;
        Ok(Answered { release: loaded.release, revision: loaded.revision, answer: question(&loaded.db)? })
    }

    /// The finished boots of a base, which go to the windows with it. None for a broken base:
    /// the screens then say so when they ask.
    pub fn finished_boots(&self, shown: &Shown) -> Vec<u32> {
        self.loaded(shown).map(|loaded| finished_boots(&loaded.db)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
