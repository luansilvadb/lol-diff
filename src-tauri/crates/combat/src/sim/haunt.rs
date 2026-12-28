//! Acting after death. The fights in which a fighter fell not long ago are fights in which it still
//! does what its kit does past death, out of everyone's reach: nothing aims at who has no health.

use super::blow::Blow;
use super::constants::{LEASH, MAX_UNITS};
use super::ledger::Ledger;
use super::memory::Burning;
use super::roster::Roster;
use super::smooth::Bounds;
use super::spread::spread;
use super::step::Step;
use crate::model::unit::Unit;
use crate::outcome::Source;

/// Of each fighter: in how many of the fights it is past its death, and the seconds left of that.
pub(crate) type Haunting = [Burning; MAX_UNITS];

/// Enemies reached by what goes off where it fell: it walks into them, and seldom into all.
const CAUGHT: f64 = 2.0;
/// Share of the fights from which there is still someone to speak of.
const SOMEONE: f64 = 1.0e-3;

/// Takes `dt` seconds off those past their death and adds who fell during them.
pub(crate) fn pass(
    roster: &Roster,
    haunting: &mut Haunting,
    (before, after): (&[f64; MAX_UNITS], &[f64; MAX_UNITS]),
    dt: f64,
) {
    for (i, unit) in roster.units.iter().enumerate() {
        let Some(past) = &unit.offense.past_death else {
            continue;
        };
        let there = &mut haunting[i];
        there.left -= dt;
        if there.left <= 0.0 {
            *there = Burning::default();
        }
        there.add(after[i] - before[i], past.seconds);
    }
}

/// Sides with someone who still acts though it fell.
pub(crate) fn haunted(roster: &Roster, haunting: &Haunting) -> [bool; 2] {
    [0, 1].map(|side| roster.team(side).any(|i| haunting[i].uses > SOMEONE))
}

/// Share of its casts that cost nothing: those made past death, `share` of the fights being there.
/// The kit that casts then does so for free.
pub(crate) fn free(unit: &Unit, share: f64) -> f64 {
    let past = unit.offense.past_death.as_ref();
    past.map_or(0.0, |past| if past.casts { share.clamp(0.0, 1.0) } else { 0.0 })
}

/// What is left of its casts and of its attacks, `share` of the fights being past its death.
pub(crate) fn able(unit: &Unit, share: f64) -> (f64, f64) {
    let kept = |does: bool| if does { 1.0 } else { 1.0 - share };
    let past = unit.offense.past_death.as_ref();
    past.map_or((1.0, 1.0), |past| (kept(past.casts), kept(past.attacks)))
}

/// Attacks a second of one that does `rate` alive, with `share` of the fights past its death.
pub(crate) fn pace(unit: &Unit, share: f64, rate: f64) -> f64 {
    let past = unit.offense.past_death.as_ref().filter(|past| past.attacks);
    let fixed = past.and_then(|past| past.attack_speed);
    fixed.map_or(rate, |fixed| rate + (fixed - rate) * share.clamp(0.0, 1.0))
}

/// What goes with its attacks only past death, `counts` of them on each enemy, at `rate` a second.
pub(crate) fn blows<L: Ledger>(step: &mut Step<L>, i: usize, counts: &[f64], rate: f64) {
    let roster = step.roster;
    let Some(past) = &roster.units[i].offense.past_death else {
        return;
    };
    let share = step.board.haunt[i].uses;
    if past.attacks && share > 0.0 {
        // The part of these attacks made past death: more than `share` where they are quicker then.
        let part = past.attack_speed.map_or(share, |fixed| fixed * share / rate.at_least(1.0e-9));
        let on = std::array::from_fn(|k| counts.get(k).copied().unwrap_or(0.0) * part.at_most(1.0));
        let by = Source::Effect(usize::from(past.source));
        step.volley(i, &past.hits, &on, Blow::ATTACK, by);
    }
}

/// What neither casts nor attacks goes off once, as the time runs out, on those around.
pub(crate) fn burst<L: Ledger>(step: &mut Step<L>, i: usize) {
    let roster = step.roster;
    let Some(past) = &roster.units[i].offense.past_death else {
        return;
    };
    let there = step.board.haunt[i];
    if past.casts || past.attacks || there.uses <= 0.0 || there.left > step.dt {
        return;
    }
    let mut on = spread(&step.aim[i], LEASH, CAUGHT, roster.crowd);
    on.iter_mut()
        .for_each(|hit| *hit *= there.uses / step.view[i].out);
    let by = Source::Effect(usize::from(past.source));
    step.volley(i, &past.hits, &on, Blow::AIMED, by);
}
