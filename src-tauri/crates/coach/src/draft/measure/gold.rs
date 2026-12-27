//! Where the gold of a lane at 14 minutes comes from: what each champion usually has, and what is
//! left over between two who meet.

use std::collections::HashMap;

use super::field::{Field, GROUPS};
use super::sums::{Solved, Sums};

/// Two who met, from the side of the first.
#[derive(Clone, Copy, Default)]
pub(super) struct Met {
    pub matches: u32,
    /// The weight of those matches and the sum of its squares, as `Solved::seen`.
    pub seen: [f64; 2],
    left: f64,
}

impl Met {
    pub fn gold(&self, pull: f64) -> f64 {
        self.left / (self.seen[0] + pull)
    }
}

pub(super) struct LaneGold {
    pub own: Solved,
    /// Under the lower of the two picks.
    pub met: HashMap<(usize, usize), Met>,
}

impl LaneGold {
    pub fn new(field: &Field, weights: &[f64], lane: usize, pull: f64) -> LaneGold {
        let used = field.seen.iter().zip(weights);
        let used = used.filter_map(|(one, &weight)| {
            let gold = one.gold?[lane];
            (weight > 0.0).then_some((one.seats.map(|side| side[lane]), weight, gold))
        });
        let used: Vec<([usize; 2], f64, f64)> = used.collect();
        let mut sums = Sums::new(field.picks.len());
        for &([mine, theirs], weight, gold) in &used {
            sums.add(weight, gold, [(mine, 1.0), (theirs, -1.0)]);
        }
        let own = sums.solve(|_| pull);
        let mut met: HashMap<(usize, usize), Met> = HashMap::new();
        for (&([mine, theirs], weight, _), left) in used.iter().zip(&own.left) {
            let turned = mine > theirs;
            let one = met.entry((mine.min(theirs), mine.max(theirs))).or_default();
            one.matches += 1;
            one.seen[0] += weight;
            one.seen[1] += weight * weight;
            one.left += weight * if turned { -left } else { *left };
        }
        LaneGold { own, met }
    }

    /// The gold left over for the first of the two.
    pub fn left_over(&self, [mine, theirs]: [usize; 2], pull: f64) -> f64 {
        let found = self.met.get(&(mine.min(theirs), mine.max(theirs)));
        let gold = found.map_or(0.0, |met| met.gold(pull));
        if mine > theirs {
            -gold
        } else {
            gold
        }
    }
}

/// The gold left over in each match, told by the other matches only. With its own among them, two
/// who met once would seem to foretell that match.
pub(super) fn left_over(
    field: &Field,
    weights: &[f64],
    lane: usize,
    [own, pair]: [f64; 2],
) -> Vec<f64> {
    let mut out = vec![0.0; field.seen.len()];
    for group in 0..GROUPS {
        let others = field.seen.iter().zip(weights);
        let others = others.map(|(one, &weight)| if one.group == group { 0.0 } else { weight });
        let gold = LaneGold::new(field, &others.collect::<Vec<_>>(), lane, own);
        let these = field.seen.iter().zip(&mut out);
        for (one, out) in these.filter(|(one, _)| one.group == group) {
            *out = gold.left_over(one.seats.map(|side| side[lane]), pair);
        }
    }
    out
}
