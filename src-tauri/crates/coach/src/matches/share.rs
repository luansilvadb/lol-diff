//! How much a second of raw defense is worth beside a second of anything else.

use super::bag::Bag;
use super::equal::Equal;
use super::regress::regress;
use super::verdict::rows;
use crate::clashes::Score;

/// The part of the raw defense of a bag that is to be counted for a second of it to win as many
/// matches as a second of its damage or of its effects. 1 is all of it, as the simulator says it.
/// `None` when the rest of the bag wins nothing either: there is nothing to hold it against.
pub fn share(bags: &[&Bag], equal: Equal) -> Option<Score> {
    let parted = |counted: f64| {
        let all = rows(bags, equal, |bag| {
            let (defense, team) = (bag.value.defense, bag.value.team);
            [defense, team - defense + counted * defense, bag.value.duel]
        });
        let [defense, rest, _] = regress(&all);
        (defense, rest.mean)
    };
    let (defense, rest) = parted(0.0);
    if rest <= 0.0 {
        return None;
    }
    let mean = defense.mean / rest;
    // Counted like that nothing is left for raw defense alone to say, but for the doubt.
    let (left, _) = parted(mean);
    Some(Score {
        mean,
        doubt: left.doubt / rest,
        count: defense.count,
    })
}
