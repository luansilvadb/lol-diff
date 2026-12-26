//! What tells the picks of a lane apart: how much more each of them gets out of the same company
//! than the usual pick of the lane would.

use advisor::Lane;

use super::company::place;
use super::table::{DraftTable, Scenes};
use crate::known::LANES;

/// The table read from one lane.
pub(crate) struct Apart<'a> {
    table: &'a DraftTable,
    /// Who plays the lane, and which share of its games.
    pub picks: Vec<(usize, f64)>,
    /// The same of every lane.
    lanes: [Vec<(usize, f64)>; LANES.len()],
    base: Scenes,
    /// What the usual pick of the lane gets out of each other one: as an enemy, and as an ally.
    usual: [Vec<Scenes>; 2],
}

pub(crate) fn plus(one: Scenes, by: f64, other: Scenes) -> Scenes {
    let mut out = one;
    for (out, other) in out.iter_mut().zip(other) {
        *out += by * other;
    }
    out
}

/// The picks of a lane with the share of its games each one has.
fn shares(table: &DraftTable, lane: Lane) -> Vec<(usize, f64)> {
    let all: Vec<(usize, f64)> = table
        .of_lane(lane)
        .map(|(at, pick)| (at, pick.rate))
        .collect();
    let games: f64 = all.iter().map(|(_, rate)| rate).sum();
    // Rates of nothing at all count everybody the same.
    let even = 1.0 / all.len().max(1) as f64;
    let share = |rate: f64| if games > 0.0 { rate / games } else { even };
    all.into_iter()
        .map(|(at, rate)| (at, share(rate)))
        .collect()
}

fn mean(all: impl Iterator<Item = (f64, Scenes)>) -> Scenes {
    all.fold(Scenes::default(), |sum, (share, told)| {
        plus(sum, share, told)
    })
}

impl<'a> Apart<'a> {
    pub fn new(table: &'a DraftTable, lane: Lane) -> Apart<'a> {
        let picks = shares(table, lane);
        let usual =
            |of: &dyn Fn(usize) -> Scenes| mean(picks.iter().map(|&(at, share)| (share, of(at))));
        let everyone = |ally: bool| {
            let others = 0..table.picks.len();
            others
                .map(|other| usual(&|at| table.with(ally, at, other)))
                .collect()
        };
        Apart {
            lanes: LANES.map(|lane| shares(table, lane)),
            base: usual(&|at| table.base(at)),
            usual: [everyone(false), everyone(true)],
            table,
            picks,
        }
    }

    /// How much better the pick does than the usual one among people as usual.
    pub fn strength(&self, me: usize) -> Scenes {
        plus(self.table.base(me), -1.0, self.base)
    }

    /// What everyone who plays `lane` changes for the pick, in the place of whoever is usual there:
    /// each with the share of the lane they play. It adds up to nothing.
    pub fn everyone(&self, ally: bool, me: usize, lane: Lane) -> Vec<(usize, f64, Scenes)> {
        let usual = &self.usual[usize::from(ally)];
        let over = |at: usize| plus(self.table.with(ally, me, at), -1.0, usual[at]);
        let all = self.lanes[place(lane)].iter();
        let mut all: Vec<_> = all.map(|&(at, share)| (at, share, over(at))).collect();
        let usual = mean(all.iter().map(|&(_, share, told)| (share, told)));
        for (_, _, told) in &mut all {
            *told = plus(*told, -1.0, usual);
        }
        all
    }
}
