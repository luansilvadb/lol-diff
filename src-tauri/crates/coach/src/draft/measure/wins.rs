//! Where the wins come from: the ten champions, a team with one type of damage, and the gold that
//! is left over in each lane between who met there.

use gamedata::DamageType;

use super::super::strength::Measured;
use super::field::{Field, Seen};
use super::sums::{Solved, Sums};

const TYPES: [DamageType; 2] = [DamageType::Ad, DamageType::Ap];
/// Matches that say nothing each of `TYPES` starts with. Far fewer than a champion does: there are
/// two of them and not hundreds, so neither has to be unusual among the others to be believed.
const TYPE_PULL: f64 = 100.0;

/// The parts of a match: every pick, then `TYPES`, then the gold left over in each lane.
pub(super) struct Wins {
    pub solved: Solved,
    picks: usize,
}

impl Wins {
    /// What a team that deals only this is short of.
    pub fn one_type(&self, damage: DamageType) -> Measured {
        let at = TYPES.iter().position(|&one| one == damage).unwrap_or(0);
        self.solved.measured(self.picks + at, TYPE_PULL)
    }

    pub fn left_over(&self, lane: usize) -> Measured {
        self.solved.measured(self.picks + TYPES.len() + lane, 0.0)
    }
}

/// How often the first side wins, whoever plays: the two halves of the map are not the same.
pub(super) fn side(field: &Field, weights: &[f64]) -> f64 {
    let all = field.seen.iter().zip(weights);
    let sum: f64 = all.map(|(one, weight)| weight * one.won).sum();
    sum / weights.iter().sum::<f64>().max(f64::MIN_POSITIVE)
}

/// For each of `TYPES`, 1 if only the first side deals nothing else and -1 if only the second.
fn types(one: &Seen) -> [f64; 2] {
    TYPES.map(|damage| {
        let [mine, theirs] = one.one_type.map(|one| f64::from(one == Some(damage)));
        mine - theirs
    })
}

/// `left_over`: by lane, the gold left over in each match, for the lanes where it is to count.
pub(super) fn wins(
    field: &Field,
    weights: &[f64],
    left_over: &[Option<Vec<f64>>; 5],
    pull: f64,
) -> Wins {
    let picks = field.picks.len();
    let side = side(field, weights);
    let mut sums = Sums::new(picks + TYPES.len() + left_over.len());
    for (at, (one, &weight)) in field.seen.iter().zip(weights).enumerate() {
        if weight <= 0.0 {
            continue;
        }
        let [mine, theirs] = one.seats;
        let champions = mine.map(|pick| (pick, 1.0)).into_iter();
        let champions = champions.chain(theirs.map(|pick| (pick, -1.0)));
        let types = types(one).into_iter().enumerate();
        let types = types.filter(|(_, more)| *more != 0.0);
        let gold = left_over.iter().enumerate();
        let gold =
            gold.filter_map(|(lane, all)| Some((TYPES.len() + lane, all.as_ref()?[at] / 100.0)));
        let others = types.chain(gold).map(|(part, much)| (picks + part, much));
        sums.add(weight, one.won - side, champions.chain(others));
    }
    let solved = sums.solve(|part| match part {
        _ if part < picks => pull,
        _ if part < picks + TYPES.len() => TYPE_PULL,
        _ => 0.0,
    });
    Wins { solved, picks }
}

/// Wins in 100 that go with each 100 gold ahead in each lane, the five lanes of a match together.
pub(super) fn leads(field: &Field, weights: &[f64]) -> Solved {
    let side = side(field, weights);
    let mut sums = Sums::new(5);
    for (one, &weight) in field.seen.iter().zip(weights) {
        if let (true, Some(gold)) = (weight > 0.0, one.gold) {
            let gold = gold.into_iter().enumerate();
            sums.add(
                weight,
                one.won - side,
                gold.map(|(lane, gold)| (lane, gold / 100.0)),
            );
        }
    }
    sums.solve(|_| 0.0)
}
