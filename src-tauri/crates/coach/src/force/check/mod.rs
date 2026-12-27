//! Whether real matches bear the list out. The rule was written before any of them was looked at:
//!
//! - Half of the matches, drawn one by one, tell what each champion really wins over the usual pick
//!   of its lane. The other half may be used to choose what is counted, and has no say here.
//! - **Together**: the correlation of the two lists, what chance does to the real one taken out.
//! - **Top and bottom**: what the best and the worst quarter by the engine won over the lane.
//! - A lane is proven when the whole interval of the first is above nothing, that of the top quarter
//!   too, and the bottom quarter won less than the usual.

mod again;
mod real;
mod weighed;

use std::collections::BTreeMap;

use super::table::Force;

pub use again::Interval;
pub use real::{real, Real};
pub use weighed::Pick;

use again::again;
use weighed::{edges, known, together, Weighed};

/// One lane held against real matches. Wins are in 100, over the usual pick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Verdict {
    /// Champions in both lists.
    pub champions: usize,
    /// How far real matches tell champions apart by more than chance, 0 to 1.
    pub reliable: f64,
    pub together: Interval,
    pub top: Interval,
    pub bottom: Interval,
}

impl Verdict {
    pub fn proven(&self) -> bool {
        self.together.low > 0.0 && self.top.low > 0.0 && self.bottom.worth < 0.0
    }
}

fn verdict(picks: &[Pick]) -> Verdict {
    let all = Weighed::new(picks);
    // Taking chance out divides by the same number in every draw: it never turns a sign.
    let share = known(&all).sqrt().max(LEAST);
    let of = |drawn: &Weighed| {
        let [top, bottom] = edges(drawn);
        [together(drawn) / share, top, bottom]
    };
    let [together, top, bottom] = again(&all, of);
    Verdict {
        champions: picks.len(),
        reliable: known(&all),
        together,
        top,
        bottom,
    }
}

/// Where real matches tell hardly anybody apart, nothing can be made of what they say.
const LEAST: f64 = 0.1;

/// By lane, as the list calls them. A lane without real matches is not there.
pub fn check(force: &Force, real: &Real) -> BTreeMap<String, Verdict> {
    let lanes = force.lanes.iter().filter_map(|(lane, of)| {
        let met = real.get(lane)?;
        let both = of.champions.iter();
        let both = both.filter_map(|(id, own)| {
            let won = met.get(id)?;
            Some(Pick {
                said: own.mean,
                won: won.worth,
                error: won.margin / 1.96,
            })
        });
        let picks: Vec<Pick> = both.collect();
        Some((lane.clone(), verdict(&picks)))
    });
    lanes.collect()
}

/// The list with what was found of each lane.
pub fn proven(mut force: Force, found: &BTreeMap<String, Verdict>) -> Force {
    for (lane, of) in &mut force.lanes {
        of.proven = found.get(lane).is_some_and(Verdict::proven);
    }
    force
}
