//! The recommendation engine over the database on screen: the base is read when a screen first
//! asks and again when it changes, and every answer says which base it was worked out with.

mod desk;
mod history;
mod load;
mod plans;
mod priority;

use std::sync::{Arc, Mutex, PoisonError};

use ::engine::plan::{ItemQuestion, Plan};
use ::engine::screens::{Answered, Asker, MatchRequest, Progress};
use ::engine::{finished_boots, Db, EngineError};

use crate::database::{GameData, Shown};
use crate::error::{Error, Result};
use desk::{Desk, Over};

type Told<T> = std::result::Result<T, EngineError>;

struct Loaded {
    release: u32,
    revision: u32,
    db: Db,
}

impl Loaded {
    // None for a base that brings nothing to work items out from.
    fn over(&self) -> Option<Over<'_>> {
        Some(Over { id: (self.release, self.revision), db: &self.db, book: self.db.book()? })
    }

    fn answered<T>(&self, answer: T) -> Answered<T> {
        Answered { release: self.release, revision: self.revision, answer }
    }
}

/// What the engine works over, kept between requests: the database, the saved matches and the
/// recommendations of items.
#[derive(Default)]
pub struct EngineHost {
    base: Mutex<Option<Arc<Loaded>>>,
    desk: Desk,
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

    fn shown(&self, data: &GameData) -> Result<Arc<Loaded>> {
        self.loaded(&data.shown().ok_or(Error::NoDatabase("there is none yet"))?)
    }

    /// Asks over the base on screen.
    pub fn ask<T>(&self, data: &GameData, question: impl FnOnce(&Db) -> Told<T>) -> Result<Answered<T>> {
        let loaded = self.shown(data)?;
        Ok(loaded.answered(question(&loaded.db)?))
    }

    /// The same for an answer with items: `asked` is what they are worked out for, as far as
    /// `wanted`.
    pub fn ask_items<T>(
        &self, data: &GameData, asked: impl FnOnce(&Db) -> Option<ItemQuestion>, by: Asker, wanted: Progress,
        answer: impl FnOnce(&Db, Option<&Plan>) -> Told<T>,
    ) -> Result<Answered<T>> {
        let loaded = self.shown(data)?;
        let plan = match (loaded.over(), asked(&loaded.db)) {
            (Some(over), Some(question)) => Some(self.desk.before(&over, by, &question, wanted)?),
            _ => None,
        };
        Ok(loaded.answered(answer(&loaded.db, plan.as_ref())?))
    }

    /// The same for the running match, whose last recommendation weighs in the next one.
    pub fn ask_match<T>(
        &self, data: &GameData, request: &MatchRequest, wanted: Progress, answer: impl FnOnce(&Db, &Plan) -> Told<T>,
    ) -> Result<Answered<T>> {
        let loaded = self.shown(data)?;
        // Without a plan there is nothing more to wait for.
        let none = || Plan { settled: true, reasoned: true, ..Plan::default() };
        let plan = loaded.over().map_or_else(none, |over| self.desk.playing(&over, request, wanted));
        Ok(loaded.answered(answer(&loaded.db, &plan)?))
    }

    /// The finished boots of a base, which go to the windows with it. None for a broken base:
    /// the screens then say so when they ask.
    pub fn finished_boots(&self, shown: &Shown) -> Vec<u32> {
        self.loaded(shown).map(|loaded| finished_boots(&loaded.db)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
