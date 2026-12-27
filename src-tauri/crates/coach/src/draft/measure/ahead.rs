//! Two whole teams, read from the same table the notes are.

use gamedata::DamageType;

use super::super::damage::{only, Damage, DEALERS};
use super::super::strength::Strength;
use crate::known::LANES;

/// By how much the first of two teams is ahead.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ahead {
    /// Wins in 100 that the champions and the damage of each team are worth.
    pub wins: f64,
    /// Gold at 14 minutes in each lane, by what each champion usually has.
    pub gold: [f64; 5],
    /// Gold and wins that who faces whom adds to those, by lane.
    pub pairs: [[f64; 2]; 5],
}

impl Ahead {
    /// Wins in 100, everything counted.
    pub fn whole(&self) -> f64 {
        self.wins + self.pairs.iter().map(|[_, wins]| wins).sum::<f64>()
    }
}

/// `sides`: the five of each, in the order of `LANES`.
pub fn ahead(table: &Strength, sides: &[[String; 5]; 2], damage: Damage) -> Ahead {
    let mut out = Ahead::default();
    for (seat, lane) in LANES.into_iter().enumerate() {
        let [mine, theirs] = [&sides[0][seat], &sides[1][seat]];
        let [me, other] = [mine, theirs].map(|id| table.own(id, lane).copied().unwrap_or_default());
        out.wins += me.wins.worth - other.wins.worth;
        out.gold[seat] = me.gold.worth - other.gold.worth;
        let pairs = table.lane(lane).pairs.as_ref();
        let met = pairs.and_then(|pairs| Some((pairs, pairs.between(mine, theirs)?.gold.worth)));
        out.pairs[seat] = met.map_or([0.0; 2], |(pairs, gold)| {
            [gold, pairs.wins(gold).unwrap_or(0.0)]
        });
    }
    let cost = |side: &[String; 5]| {
        let one: Option<DamageType> = only(side.iter().take(DEALERS).map(|id| damage(id)));
        one.and_then(|one| table.one_type(one)).unwrap_or(0.0)
    };
    out.wins += cost(&sides[0]) - cost(&sides[1]);
    out
}
