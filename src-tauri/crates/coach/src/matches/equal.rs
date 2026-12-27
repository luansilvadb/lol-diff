//! What has to be the same before one bag is held against another.

use serde::Serialize;

use super::bag::Bag;

/// How much is held equal, besides the champion, the lane and the minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Equal {
    /// What the shop and the scoreboard know: gold, level, the lead of the team, what the bag cost
    /// and how many finished items are in it. A second is as good as the next one.
    Purse,
    /// The same and the rest of the fight: how it goes with my bag empty. That is how the engine
    /// chooses, with everyone else already there. Without it a bag is praised or blamed for its
    /// company: raw defense is worth more in a fight that is being lost, effects in one being won.
    Fight,
}

const FIGURES: usize = 9;
/// Places where the effect of a figure may bend: a lead of ten thousand is not ten leads of one.
const BENDS: usize = 4;
pub(super) const WIDTH: usize = FIGURES * (1 + BENDS);

fn figures(bag: &Bag) -> [f64; FIGURES] {
    let [rest, mine, allies, enemies] = bag.rest;
    let stats = &bag.stats;
    [
        stats.price,
        bag.gold,
        bag.level,
        bag.lead,
        stats.finished,
        rest,
        mine,
        allies,
        enemies,
    ]
}

/// The values that part a column in as many equal pieces.
pub(crate) fn bends<const N: usize>(column: &[f64]) -> [f64; N] {
    let mut sorted = column.to_vec();
    sorted.sort_by(f64::total_cmp);
    std::array::from_fn(|n| {
        let at = (n + 1) * sorted.len() / (N + 1);
        sorted.get(at).copied().unwrap_or(0.0)
    })
}

impl Equal {
    pub const ALL: [Equal; 2] = [Equal::Purse, Equal::Fight];

    pub fn name(self) -> &'static str {
        match self {
            Equal::Purse => "gold, level, lead and price equal",
            Equal::Fight => "the rest of the fight equal too",
        }
    }

    /// For each bag, what is held equal: columns of zeros are not.
    pub(super) fn of(self, bags: &[&Bag]) -> Vec<[f64; WIDTH]> {
        let all: Vec<[f64; FIGURES]> = bags.iter().map(|bag| figures(bag)).collect();
        let kept = match self {
            Equal::Purse => 5,
            Equal::Fight => FIGURES,
        };
        let mut out = vec![[0.0; WIDTH]; all.len()];
        for at in 0..kept {
            let column: Vec<f64> = all.iter().map(|row| row[at]).collect();
            let bends: [f64; BENDS] = bends(&column);
            for (row, value) in out.iter_mut().zip(column) {
                row[at] = value;
                for (n, bend) in bends.iter().enumerate() {
                    if self == Equal::Fight {
                        row[FIGURES + at * BENDS + n] = (value - bend).max(0.0);
                    }
                }
            }
        }
        out
    }
}
