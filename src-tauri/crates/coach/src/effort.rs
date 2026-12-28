//! How much work a recommendation may take, and how to call it off.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use advisor::Config;

use crate::judge::How;
use crate::lineup::LINEUPS;
use crate::problem::Problem;

/// Pulled by whoever no longer waits for an answer. Its copies are the same signal: one stays with
/// whoever may pull it, the other goes in the `Effort`.
#[derive(Clone, Debug, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn pull(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn pulled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// `done`, unless nobody waits for it: what was worked out after that is not an answer.
    pub(crate) fn unless<T>(&self, done: T) -> Result<T, Problem> {
        if self.pulled() {
            Err(Problem::Stopped)
        } else {
            Ok(done)
        }
    }
}

/// The same signal, not the same state.
impl PartialEq for Stop {
    fn eq(&self, other: &Stop) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Effort {
    pub planner: Config,
    /// Line-ups averaged while somebody in the match is unknown.
    pub lineups: usize,
    /// Runs every fight three times, a little apart (`combat::simulate_steady`). The README says
    /// why it is not the usual way.
    pub steady: bool,
    /// Why: tells only what a match of ordinary length gets to and still holds by then, as a whole
    /// build is told. What a build has beyond that takes as long to look at as the rest of it.
    pub ordinary: bool,
    pub stop: Stop,
}

impl Default for Effort {
    fn default() -> Self {
        Effort {
            planner: Config::default(),
            lineups: LINEUPS,
            steady: false,
            ordinary: false,
            stop: Stop::default(),
        }
    }
}

impl Effort {
    pub(crate) fn how(&self) -> How {
        let simulator = if self.steady {
            combat::simulate_steady
        } else {
            combat::simulate
        };
        How {
            simulator,
            stop: self.stop.clone(),
            ..How::default()
        }
    }
}
