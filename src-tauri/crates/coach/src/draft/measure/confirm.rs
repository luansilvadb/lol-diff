//! Whether who faces whom in a lane tells anything of matches it was not counted from.

use super::super::damage::Damage;
use super::super::strength::{Measured, Strength};
use super::ahead::{ahead, Ahead};
use super::played::Played;

/// How much closer the guess of each match comes with the pairs of a lane, in squares.
#[derive(Clone, Copy, Debug, Default)]
pub struct Confirmed {
    pub gold: Measured,
    pub wins: Measured,
}

/// What of the pairs of a lane goes in the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    pub gold: bool,
    pub wins: bool,
}

impl Kept {
    pub const ALL: Kept = Kept {
        gold: true,
        wins: true,
    };
}

impl Confirmed {
    /// Each number where it helps by more than chance. Their wins come from their gold.
    pub fn kept(&self) -> Kept {
        let helps = |one: Measured| one.is_proven() && one.worth > 0.0;
        let gold = helps(self.gold);
        let wins = gold && helps(self.wins);
        Kept { gold, wins }
    }
}

/// `left` is what a guess misses by, and `more` what the pairs would add to it.
fn closer(left: f64, more: f64) -> f64 {
    left.powi(2) - (left - more).powi(2)
}

/// `side`: how often the first side wins, whoever plays.
pub(super) fn confirm(
    table: &Strength,
    side: f64,
    judged: &[&Played],
    damage: Damage,
) -> [Confirmed; 5] {
    let said = judged.iter().map(|one| ahead(table, &one.sides, damage));
    let said: Vec<Ahead> = said.collect();
    let all = || judged.iter().zip(&said);
    std::array::from_fn(|lane| Confirmed {
        gold: Measured::mean(all().filter_map(|(one, said)| {
            let [mine, theirs] = one.at14.as_ref()?.map(|side| side[lane][0]);
            let left = mine - theirs - said.gold[lane];
            Some(closer(left, said.pairs[lane][0]))
        })),
        wins: Measured::mean(all().map(|(one, said)| {
            let more = said.pairs[lane][1];
            closer(one.wins(0) - side - (said.whole() - more), more)
        })),
    })
}
