//! The recommendation engine over the database on screen: the base is read as soon as it is there,
//! or when a screen asks before that, and every answer says which base it was worked out with.

mod ahead;
mod desk;
mod failures;
mod history;
mod load;
mod plans;
mod priority;
mod work;

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use ::engine::plan::{ItemQuestion, Plan};
use ::engine::screens::{Answered, Asker, MatchRequest, Progress, ScreenRequest, WhyCard, WhyRequest};
use ::engine::{finished_boots, Db, EngineError};

use crate::database::{GameData, Shown};
use crate::error::{Error, Result};
use desk::Desk;
use failures::{caught, Failures, Situation};
use work::Over;

type Told<T> = std::result::Result<T, EngineError>;

struct Loaded {
    release: u32,
    revision: u32,
    db: Db,
}

impl Loaded {
    // None for a base that brings nothing to work items out from.
    fn over(&self) -> Option<Over<'_>> {
        Some(Over { id: self.id(), db: &self.db, book: self.db.book()? })
    }

    fn id(&self) -> (u32, u32) {
        (self.release, self.revision)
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
    /// `root`: the data folder, where failures are kept; `app`: the version that had them.
    pub fn new(root: &Path, app: String) -> Self {
        let failures = Failures::new(root.join(failures::FOLDER), app);
        EngineHost { desk: Desk::new(failures), ..EngineHost::default() }
    }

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

    fn shown(&self, data: &GameData) -> Result<Arc<Loaded>> {
        self.loaded(&data.shown().ok_or(Error::NoDatabase("there is none yet"))?)
    }

    // A failure of the engine is an error like any other, and the app goes on. `asked` and the
    // question of `plan` are what it takes to look into it.
    fn told<T>(
        &self, loaded: &Loaded, asked: impl FnOnce() -> ScreenRequest, plan: Option<&Plan>, answer: impl FnOnce() -> Told<T>,
    ) -> Result<Answered<T>> {
        let told = caught(answer).map_err(|error| {
            let question = plan.map(|plan| &plan.question);
            self.desk.failures.keep(loaded.id(), &error, Situation { question, screen: Some(asked()), ..Situation::default() });
            Error::NoAnswer(error)
        })?;
        Ok(loaded.answered(told?))
    }

    /// Asks over the base on screen. `asked`: all that `answer` goes by, for when it fails.
    pub fn ask<T>(
        &self, data: &GameData, asked: impl FnOnce() -> ScreenRequest, answer: impl FnOnce(&Db) -> Told<T>,
    ) -> Result<Answered<T>> {
        let loaded = self.shown(data)?;
        self.told(&loaded, asked, None, || answer(&loaded.db))
    }

    /// The same for an answer with items: `question` is what they are worked out for, as far as
    /// `wanted`.
    pub fn ask_items<T>(
        &self, data: &GameData, asked: impl FnOnce() -> ScreenRequest, question: impl FnOnce(&Db) -> Option<ItemQuestion>,
        by: Asker, wanted: Progress, answer: impl FnOnce(&Db, Option<&Plan>) -> Told<T>,
    ) -> Result<Answered<T>> {
        let loaded = self.shown(data)?;
        let plan = match (loaded.over(), question(&loaded.db)) {
            (Some(over), Some(question)) => Some(self.desk.before(&over, by, &question, wanted)?),
            _ => None,
        };
        self.told(&loaded, asked, plan.as_ref(), || answer(&loaded.db, plan.as_ref()))
    }

    /// The same for the running match, whose last recommendation weighs in the next one.
    pub fn ask_match<T>(
        &self, data: &GameData, request: &MatchRequest, wanted: Progress, answer: impl FnOnce(&Db, &Plan) -> Told<T>,
    ) -> Result<Answered<T>> {
        let loaded = self.shown(data)?;
        let plan = loaded.over().map(|over| self.desk.playing(&over, request, wanted));
        // Without a plan there is nothing more to wait for.
        let none = Plan { settled: true, reasoned: true, ..Plan::default() };
        let asked = || ScreenRequest::Match(request.clone());
        self.told(&loaded, asked, plan.as_ref(), || answer(&loaded.db, plan.as_ref().unwrap_or(&none)))
    }

    /// What weighed in a recommendation on screen, as far as it is known or, with `whole`, all of it.
    pub fn why(&self, data: &GameData, request: &WhyRequest, whole: bool) -> Result<Answered<WhyCard>> {
        let loaded = self.shown(data)?;
        let card = loaded.over().map(|over| self.desk.why(&over, request, whole)).transpose()?;
        Ok(loaded.answered(card.unwrap_or_default()))
    }

    /// The finished boots of a base, which go to the windows with it. None for a broken base:
    /// the screens then say so when they ask.
    pub fn finished_boots(&self, shown: &Shown) -> Vec<u32> {
        self.loaded(shown).map(|loaded| finished_boots(&loaded.db)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
