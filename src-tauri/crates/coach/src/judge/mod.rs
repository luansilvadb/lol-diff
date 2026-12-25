//! Answers how many seconds of fighting a set of items is worth in this match: the others are
//! put in place once for every minute asked about, and only my items change.

mod field;
mod fight;
mod hunt;
mod reach;
mod stage;
mod threat;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use advisor::{Held, Judge, Scene};

pub(crate) use fight::Simulator;
pub(crate) use reach::{approach, escape, farthest, reach};
pub(crate) use stage::Stage;
pub(crate) use threat::{hunters, threats, MOST_THREATS};

use crate::book::Book;
use crate::future::Actor;
use crate::lineup::Party;

pub(crate) struct MatchJudge<'a> {
    pub book: &'a Book<'a>,
    pub me: Actor,
    pub party: Party,
    simulator: Simulator,
    /// By the bits of the minute: the advisor asks about a few fixed ones.
    stages: Mutex<BTreeMap<u64, Arc<Stage<'a>>>>,
    refused: AtomicUsize,
}

impl<'a> MatchJudge<'a> {
    pub fn new(book: &'a Book<'a>, me: Actor, party: Party, simulator: Simulator) -> Self {
        MatchJudge {
            book,
            me,
            party,
            simulator,
            stages: Mutex::new(BTreeMap::new()),
            refused: AtomicUsize::new(0),
        }
    }

    /// The field at `minute`, built the first time it is asked for.
    pub fn stage(&self, minute: f64) -> Arc<Stage<'a>> {
        let build = || Arc::new(Stage::new(self, minute, self.simulator));
        // Others wait while one thread builds it, instead of all building the same.
        match self.stages.lock() {
            Ok(mut stages) => stages.entry(minute.to_bits()).or_insert_with(build).clone(),
            Err(_) => build(),
        }
    }

    /// Fights the simulator would not run; anything but 0 is a fault in a sheet.
    pub fn refused(&self) -> usize {
        self.refused.load(Ordering::Relaxed)
    }
}

impl Judge for MatchJudge<'_> {
    fn margin(&self, held: &Held, scene: Scene, minute: f64) -> f64 {
        let stage = self.stage(minute);
        stage.margin(held, scene, self.simulator, &self.refused)
    }
}
