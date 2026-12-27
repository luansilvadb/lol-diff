//! What people do: how often each item was made at each step, counted apart in the two halves of the
//! matches, so that nobody is told to be with the majority by their own purchase.

use std::collections::BTreeMap;

use advisor::Lane;

use super::read::hidden;
use super::record::Decision;

/// Fewer decisions than this in a lane say too little of what is usual there, and those of the
/// champion in every lane speak for it.
const LEAST: usize = 100;
/// What was made less often than this was made by nobody, as far as proof goes.
pub const UNTRIED: usize = 30;

type Times = BTreeMap<u32, usize>;

/// The place of a decision: the lane, by `Lane as usize`, or 5 for all of them, the step, and the half.
type Place = (usize, usize, bool);

const ANY: usize = 5;

/// How often everything was made with one champion.
#[derive(Clone, Debug, Default)]
pub struct Made(BTreeMap<Place, Times>);

impl Made {
    pub fn of(all: &[Decision], seed: u64) -> Made {
        let picks = all.iter().map(|one| {
            let half = hidden(one.key(), seed);
            (one.lane(), one.slot, half, one.pick)
        });
        Made::counted(picks)
    }

    /// From the lane, the step, the half and what was made.
    pub fn counted(all: impl Iterator<Item = (Lane, usize, bool, u32)>) -> Made {
        let mut out = Made::default();
        for (lane, step, half, pick) in all {
            for lane in [lane as usize, ANY] {
                let times = out.0.entry((lane, step, half)).or_default();
                *times.entry(pick).or_default() += 1;
            }
        }
        out
    }

    /// What was made in the half that a match of `half` is not in.
    fn others(&self, lane: Lane, step: usize, half: bool) -> Option<&Times> {
        let own = self.0.get(&(lane as usize, step, !half));
        let enough = own.filter(|times| times.values().sum::<usize>() >= LEAST);
        enough.or_else(|| self.0.get(&(ANY, step, !half)))
    }

    /// What most people make there, by the other half, of what `may` still be made.
    pub fn usual(
        &self,
        lane: Lane,
        step: usize,
        half: bool,
        may: impl Fn(u32) -> bool,
    ) -> Option<u32> {
        let times = self.others(lane, step, half)?.iter();
        let times = times.filter(|(&id, _)| may(id));
        let most = times.max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)));
        most.map(|(&id, _)| id)
    }

    /// The part of them that makes `id` there, by the other half.
    pub fn share(&self, lane: Lane, step: usize, half: bool, id: u32) -> f64 {
        let Some(times) = self.others(lane, step, half) else {
            return 0.0;
        };
        let all: usize = times.values().sum();
        times.get(&id).copied().unwrap_or(0) as f64 / all.max(1) as f64
    }

    /// How often `id` was made at this step in any lane, both halves together.
    pub fn times(&self, step: usize, id: u32) -> usize {
        let both = [false, true].map(|half| self.0.get(&(ANY, step, half)));
        let times = both.into_iter().flatten();
        times.filter_map(|times| times.get(&id)).sum()
    }
}
