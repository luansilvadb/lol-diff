//! Which allies a friendly parcel goes to.

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::put::put;
use super::step::Step;
use crate::input::AllyPick;
use crate::model::parcel::Parcel;
use crate::outcome::Source;

pub(crate) fn to_allies<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    pick: AllyPick,
    by: Source,
    (uses, dealt): (f64, f64),
) {
    let team = step.roster.team(step.roster.side(i));
    if pick == AllyPick::All {
        for j in team {
            put(step, i, j, parcel, by, (uses, dealt));
        }
        return;
    }
    let mut weights = [0.0; MAX_SIDE];
    let (mut total, mut others) = (0.0, 0.0);
    for (slot, j) in weights.iter_mut().zip(team.clone()) {
        let view = &step.view[j];
        if j == i {
            continue;
        }
        let threat = step.roster.units[j].threat.iter().sum::<f64>() + 1.0;
        let liking = match pick {
            AllyPick::Strongest => (threat / 100.0).powi(2),
            AllyPick::Weakest => (100.0 / threat).powi(2),
            AllyPick::Neediest | AllyPick::All => (0.05 + view.missing).powi(4),
        };
        *slot = liking * view.weight;
        total += *slot;
        others += view.weight;
    }
    // The caster takes what there is no ally to take.
    let presence = if total > 0.0 { others.min(1.0) } else { 0.0 };
    if presence > 0.0 {
        for (weight, j) in weights.iter().zip(team) {
            let part = uses * presence * weight / total;
            if part > 0.0 {
                put(step, i, j, parcel, by, (part, dealt * part / uses));
            }
        }
    }
    let kept = 1.0 - presence;
    if kept > 0.0 {
        put(step, i, i, parcel, by, (uses * kept, dealt * kept));
    }
}
