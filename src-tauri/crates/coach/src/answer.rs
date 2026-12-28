//! What a recommendation says.

use advisor::{Explanation, Previous, Shop};
use serde::{Deserialize, Serialize};

/// The recommendation for one moment of a match.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Answer {
    /// What is still to be completed, in order, boots included.
    pub order: Vec<u32>,
    /// The boots of that order and the minute they should be ready, when they are to come.
    pub boots: Option<(u32, Option<f64>)>,
    /// The minute each item of the order is expected to be ready, as far as anyone can tell.
    pub ready: Vec<(u32, f64)>,
    /// What to buy right now, the starting item first at the start of a match.
    pub buy_now: Shop,
    /// Seconds of fighting per fight, averaged over the rest of the match, over buying nothing.
    pub gain: f64,
    /// The best order that starts differently, and how many seconds behind it is.
    pub runner_up: Option<(Vec<u32>, f64)>,
    /// Other orders as good as `order`, each with something none before it has.
    pub also: Vec<Vec<u32>>,
    /// The last recommendation still stands.
    pub kept: bool,
    /// Only the boots changed: those that left and those in their place.
    pub swapped: Option<(u32, u32)>,
    /// To be handed back in `Match::previous`.
    pub previous: Previous,
    /// Questions asked to the judge.
    pub calls: usize,
    /// Fights the simulator refused to run. Anything but 0 is a fault in a sheet.
    pub refused: usize,
}

/// Who a fight was against, and what it counts for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Matchup {
    pub allies: Vec<String>,
    pub enemies: Vec<String>,
    /// My side finds the other.
    pub finds: bool,
    pub share: f64,
}

/// Why that answer. For development only.
#[derive(Clone, Debug)]
pub struct Reasons {
    pub path: Explanation,
    /// The fights of each scene, a few minutes from now.
    pub lane: Vec<Matchup>,
    pub encounter: Vec<Matchup>,
    pub team: Vec<Matchup>,
    /// Seconds per 1000 gold that each plain stat gives me, best first.
    pub stats: Vec<(String, f64)>,
    /// Items left out for giving me nothing.
    pub dropped: Vec<u32>,
    /// Seconds each finished item gives by scene, ten minutes ahead, on top of what I hold now:
    /// the ones worth most for their price first.
    pub first: Vec<(u32, [f64; 3])>,
    /// Microseconds a question takes in each scene, on one thread.
    pub cost: [f64; 3],
}
