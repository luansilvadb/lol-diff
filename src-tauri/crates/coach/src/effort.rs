//! How much work a recommendation may take.

use advisor::Config;

use crate::judge::Simulator;
use crate::lineup::LINEUPS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effort {
    pub planner: Config,
    /// Line-ups averaged while somebody in the match is unknown.
    pub lineups: usize,
    /// Runs every fight three times, a little apart (`combat::simulate_steady`). The README says
    /// why it is not the usual way.
    pub steady: bool,
}

impl Default for Effort {
    fn default() -> Self {
        Effort {
            planner: Config::default(),
            lineups: LINEUPS,
            steady: false,
        }
    }
}

impl Effort {
    pub(crate) fn simulator(&self) -> Simulator {
        if self.steady {
            combat::simulate_steady
        } else {
            combat::simulate
        }
    }
}
