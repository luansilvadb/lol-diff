//! What the app shows and what it knows about it. One thread drives it: `open`, then `mend` and
//! `look`, over and over. Everything here blocks.

use std::time::{Duration, SystemTime};

use crate::{damaged, is_readable, status, Base, Bases, Depth, Error, Fetch, Problem, Schedule, Seen, Situation};

pub struct Keeper {
    bases: Bases,
    shown: Option<Base>,
    /// Newer than `shown` while it cannot be read.
    newest: Option<Base>,
    /// Grows whenever the files on screen change, so that they are read again.
    revision: u32,
    seen: Option<Seen>,
    /// Of the last look.
    failure: Option<Error>,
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
        let mut keeper = Self { bases, shown: None, newest: None, revision: 0, seen: None, failure: None, unmended: None, mended: false, schedule: Schedule::default() };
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
        let failure = self.failure.as_ref().or(self.unmended.as_ref());
        let message = failure.map(ToString::to_string);
        let status = status(self.shown.as_ref(), self.newest.as_ref(), self.seen.as_ref(), message.as_deref());
        Situation { status, problem: failure.map(Problem::of) }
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
        let round = self.bases.update(fetch);
        if let Some(index) = round.index {
            self.seen = Some(Seen { index, at: SystemTime::now() });
        }
        self.failure = round.error;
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
        self.newest = self.bases.active();
    }
}
