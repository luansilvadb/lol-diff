//! Who a champion does well or badly against in its lane, where matches already played prove it.

use advisor::Lane;

use crate::draft::{Pair, Strength};

#[derive(Clone, Debug, PartialEq)]
pub struct Versus {
    pub champion: String,
    /// The gold left over against this one, after what both usually have.
    pub met: Pair,
}

/// Those it does better or worse against than the two of them usually do, by more than chance
/// gives: the best to face first. Empty where who faces whom was not found to change anything.
pub fn counters(table: &Strength, champion: &str, lane: Lane) -> Vec<Versus> {
    let Some(pairs) = &table.lane(lane).pairs else {
        return Vec::new();
    };
    let others = table.lane(lane).champions.keys();
    let faced = others.filter_map(|other| {
        let met = pairs.between(champion, other)?;
        let champion = other.clone();
        met.gold.is_proven().then_some(Versus { champion, met })
    });
    let mut all: Vec<Versus> = faced.collect();
    all.sort_by(|a, b| b.met.gold.worth.total_cmp(&a.met.gold.worth));
    all
}
