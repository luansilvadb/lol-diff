//! Cause and effect: whoever is being killed buys defense, and loses because of the killing. So the
//! bag of later is looked at with everything equal that was there before it was bought.

use std::collections::BTreeMap;

use serde::Serialize;

use super::bag::Bag;
use super::equal::{Equal, WIDTH};
use super::regress::{levelled, regress, Row};
use super::verdict::numbered;
use crate::clashes::Score;
use crate::known::LANES;

/// What was bought between two minutes, by who had equal bags and equal matches at the first.
#[derive(Clone, Debug, Serialize)]
pub struct Later {
    pub from: f64,
    pub to: f64,
    pub equal: Equal,
    /// Points of a hundred matches for each second, by `PIECES`.
    pub parts: [Score; 3],
}

/// The parts of the bag and what `Equal::Fight` holds equal.
const BEFORE: usize = 3 + WIDTH;
const BOTH: usize = BEFORE + WIDTH;

/// With `Equal::Purse` only what was there at `from` is equal, and what is bought gets the credit
/// of a match that went well meanwhile. With `Equal::Fight` so is what there is at `to`.
pub fn later(bags: &[&Bag], (from, to): (f64, f64), equal: Equal) -> Later {
    let at = |minute: f64| -> Vec<&Bag> {
        bags.iter()
            .copied()
            .filter(|bag| bag.minute == minute)
            .collect()
    };
    let lane = |bag: &Bag| LANES.iter().position(|lane| *lane == bag.lane);
    let key = |bag: &Bag| (bag.game, bag.won, lane(bag));
    let old = at(from);
    let before = old.iter().zip(Equal::Fight.of(&old));
    let before: BTreeMap<(u32, bool, Option<usize>), [f64; BEFORE]> = before
        .map(|(bag, equal)| {
            let all = bag.value.parts().into_iter().chain(equal);
            let mut line = [0.0; BEFORE];
            line.iter_mut()
                .zip(all)
                .for_each(|(place, one)| *place = one);
            (key(bag), line)
        })
        .collect();
    let now: Vec<&Bag> = at(to)
        .into_iter()
        .filter(|bag| before.contains_key(&key(bag)))
        .collect();
    let mut lines = Vec::with_capacity(now.len());
    for (bag, current) in now.iter().zip(Equal::Fight.of(&now)) {
        let mut line = [0.0; BOTH];
        let old = before.get(&key(bag)).copied().unwrap_or([0.0; BEFORE]);
        // What was paid for them is equal in any case: the first figure of `Equal` is the price.
        let kept = if equal == Equal::Fight { WIDTH } else { 1 };
        let all = old.into_iter().chain(current.into_iter().take(kept));
        line.iter_mut()
            .zip(all)
            .for_each(|(place, one)| *place = one);
        lines.push(line);
    }
    let rows = now.iter().zip(numbered(&now)).map(|(bag, group)| Row {
        game: bag.game,
        group,
        figures: bag.value.parts(),
        won: 100.0 * f64::from(u8::from(bag.won)),
    });
    let rows: Vec<Row<3>> = rows.collect();
    Later {
        from,
        to,
        equal,
        parts: regress(&levelled(&rows, &lines)),
    }
}
