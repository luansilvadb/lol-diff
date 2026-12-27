//! The table of some matches, once it is chosen how to count them.

use std::collections::BTreeMap;

use gamedata::DamageType;

use super::super::strength::{Counted, Measured, OfLane, Own, Pair, Pairs, Strength};
use super::choose::Choice;
use super::confirm::Kept;
use super::field::Field;
use super::gold::{left_over, LaneGold};
use super::sums::{margin, Solved};
use super::wins::{leads, wins, Wins};
use crate::known::LANES;

/// Matches of a champion in a lane before anything is said of it there. Its own word is then worth
/// a seventh or so of the usual one's, and its gold is known to some 150.
const ENOUGH: u32 = 200;
/// The same for two who meet. All the others together change what is foretold by nothing.
const MET: u32 = 30;

fn rounded(one: Measured, unit: f64) -> Measured {
    let [worth, margin] = <[f64; 2]>::from(one).map(|n| (n * unit).round() / unit);
    // No minus zero in the file.
    Measured {
        worth: worth + 0.0,
        margin,
    }
}

/// What everything is told against: the picks of a lane, each by how much it is played.
fn usual(field: &Field, solved: &Solved, lane: usize) -> f64 {
    let (mut sum, mut all) = (0.0, 0.0);
    for (at, (_, of)) in field.picks.iter().enumerate() {
        if *of == lane {
            let [weight, _] = solved.seen[at];
            sum += weight * solved.worth[at];
            all += weight;
        }
    }
    sum / all.max(f64::MIN_POSITIVE)
}

struct Making<'a> {
    field: &'a Field,
    choice: &'a Choice,
    kept: &'a [Kept; 5],
    wins: Wins,
    gold: Vec<LaneGold>,
    /// Matches of each pick.
    matches: Vec<u32>,
}

impl Making<'_> {
    fn over(&self, solved: &Solved, at: usize, pull: f64, usual: f64, unit: f64) -> Measured {
        let mut one = solved.measured(at, pull);
        one.worth -= usual;
        rounded(one, unit)
    }

    fn champions(&self, lane: usize) -> BTreeMap<String, Own> {
        let (wins, gold) = (&self.wins.solved, &self.gold[lane].own);
        let [usual_wins, usual_gold] = [wins, gold].map(|one| usual(self.field, one, lane));
        let all = self.field.picks.iter().enumerate();
        let known = all.filter(|(at, (_, of))| *of == lane && self.matches[*at] >= ENOUGH);
        let own = known.map(|(at, (champion, _))| {
            let own = Own {
                matches: self.matches[at],
                wins: self.over(wins, at, self.choice.wins, usual_wins, 100.0),
                gold: self.over(gold, at, self.choice.gold, usual_gold, 1.0),
            };
            (champion.clone(), own)
        });
        own.collect()
    }

    fn pairs(&self, lane: usize) -> Pairs {
        let (gold, pull) = (&self.gold[lane], self.choice.pairs[lane]);
        let mut met: BTreeMap<String, BTreeMap<String, Pair>> = BTreeMap::new();
        for (&(one, other), counted) in &gold.met {
            let known = [one, other].iter().all(|&at| self.matches[at] >= ENOUGH);
            if !known || counted.matches < MET {
                continue;
            }
            let [first, second] = [one, other].map(|at| self.field.picks[at].0.clone());
            let turned = first > second;
            let left = counted.gold(pull);
            let of = Measured {
                worth: if turned { -left } else { left },
                margin: margin(gold.own.spread, counted.seen, pull),
            };
            let pair = Pair {
                matches: counted.matches,
                gold: rounded(of, 1.0),
            };
            let (first, second) = if turned {
                (second, first)
            } else {
                (first, second)
            };
            met.entry(first).or_default().insert(second, pair);
        }
        let worth = self.wins.left_over(lane);
        Pairs {
            worth: self.kept[lane].wins.then(|| rounded(worth, 1000.0)),
            met,
        }
    }

    fn one_type(&self, damage: DamageType) -> Counted {
        let teams = self.field.seen.iter().flat_map(|one| one.one_type);
        Counted {
            matches: teams.filter(|&one| one == Some(damage)).count() as u32,
            wins: rounded(self.wins.one_type(damage), 100.0),
        }
    }
}

/// `kept`: what of who faces whom goes in, by lane.
pub(super) fn table(field: &Field, choice: &Choice, kept: &[Kept; 5]) -> Strength {
    let weights = field.weights(choice.half_life, 0.0);
    let mut matches = vec![0; field.picks.len()];
    let mut patches = vec![0; field.patches.len()];
    for one in &field.seen {
        one.seats
            .iter()
            .flatten()
            .for_each(|&pick| matches[pick] += 1);
        patches[field.patches.len() - 1 - one.age as usize] += 1;
    }
    let left = std::array::from_fn(|lane| {
        let pulls = [choice.gold, choice.pairs[lane]];
        kept[lane]
            .wins
            .then(|| left_over(field, &weights, lane, pulls))
    });
    let gold = (0..LANES.len()).map(|lane| LaneGold::new(field, &weights, lane, choice.gold));
    let making = Making {
        field,
        choice,
        kept,
        wins: wins(field, &weights, &left, choice.wins),
        gold: gold.collect(),
        matches,
    };
    let leads = leads(field, &weights);
    Strength {
        patches: field.patches.iter().cloned().zip(patches).collect(),
        half_life: choice.half_life,
        physical: making.one_type(DamageType::Ad),
        magic: making.one_type(DamageType::Ap),
        lanes: std::array::from_fn(|lane| OfLane {
            lead: rounded(leads.measured(lane, 0.0), 1000.0),
            champions: making.champions(lane),
            pairs: kept[lane].gold.then(|| making.pairs(lane)),
        }),
    }
}
