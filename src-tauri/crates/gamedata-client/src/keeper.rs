//! What the app shows and what it knows about it. One thread drives it: `open`, then `mend` and
//! `look`, over and over. Everything here blocks.

use std::time::Duration;

use crate::{damaged, is_readable, Base, Bases, Depth, Error, Fetch, Problem, Schedule, Situation};

pub struct Keeper {
    bases: Bases,
    shown: Option<Base>,
    /// Grows whenever the files on screen change, so that they are read again.
    revision: u32,
    /// Of the last look.
    failure: Option<Error>,
    /// Looks failed in a row, apart from the schedule, which also counts the repair: only the source
    /// of the data being out is told.
    failed_looks: u32,
    /// Of the repair, while it is still to be done.
    unmended: Option<Error>,
    mended: bool,
    schedule: Schedule,
}

impl Keeper {
    /// The start of the app. Old releases are removed only while the newest base is readable: an
    /// older one may be what stands in for a damaged one. A folder that cannot be removed now is
    /// tried again at the next start.
    pub fn open(bases: Bases) -> Self {
        if bases.active().as_ref().is_some_and(is_readable) {
            let _ = bases.clean();
        }
        let mut keeper = Self { bases, shown: None, revision: 0, failure: None, failed_looks: 0, unmended: None, mended: false, schedule: Schedule::default() };
        keeper.choose(false);
        keeper
    }

    pub fn shown(&self) -> Option<&Base> {
        self.shown.as_ref()
    }

    pub fn revision(&self) -> u32 {
        self.revision
    }

    pub fn situation(&self) -> Situation {
        Situation { problem: self.failure.as_ref().map(Problem::of), fetch_failing: self.failed_looks > 1 }
    }

    /// Why the repair is still to be done: for the log only, never for the screen.
    pub fn unmended(&self) -> Option<&Error> {
        self.unmended.as_ref()
    }

    /// Checks every file of the newest base and downloads the damaged ones again. Once per run of
    /// the app: tried at each call until it works.
    pub fn mend(&mut self, fetch: &dyn Fetch) {
        if self.mended {
            return;
        }
        let Some(newest) = self.bases.active() else {
            self.mended = true;
            return;
        };
        let broken = damaged(&newest, Depth::Full);
        let outcome = self.bases.repair(fetch, &newest, &broken);
        // A repair cut short may still have brought some files back.
        let rewritten = !broken.is_empty() && (outcome.is_ok() || damaged(&newest, Depth::Full).len() < broken.len());
        self.mended = outcome.is_ok();
        self.unmended = outcome.err();
        self.choose(rewritten);
    }

    /// One look for new data. Returns how long to wait before the next one.
    pub fn look(&mut self, fetch: &dyn Fetch) -> Duration {
        self.failure = self.bases.update(fetch).error;
        self.failed_looks = if self.failure.is_some() { self.failed_looks.saturating_add(1) } else { 0 };
        self.choose(false);
        if self.shown.is_none() {
            self.schedule.without_base()
        } else {
            self.schedule.after(self.failure.is_none() && self.unmended.is_none())
        }
    }

    fn choose(&mut self, rewritten: bool) {
        let next = self.bases.readable();
        if rewritten || next.as_ref().map(|base| &base.dir) != self.shown.as_ref().map(|base| &base.dir) {
            self.revision += 1;
        }
        self.shown = next;
    }
}
