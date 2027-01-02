//! Which allies a friendly parcel goes to.

use super::apart;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::ledger::Ledger;
use super::near::within;
use super::put::put;
use super::roster::Roster;
use super::state::State;
use super::step::Step;
use super::view::View;
use crate::input::AllyPick;
use crate::model::cast::Allies;
use crate::model::parcel::Parcel;
use crate::outcome::Source;

/// Seconds of the damage it is taking that count as an ally already being in danger.
const SOON: f64 = 3.0;
/// The danger or need that someone unhurt still counts with.
const CALM: f64 = 0.05;

pub(crate) fn to_allies<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    allies: Allies,
    by: Source,
    dose: (f64, f64, f64),
) {
    let helped = match allies.pick {
        AllyPick::All | AllyPick::Others => to_all(step, i, parcel, allies, by, dose),
        _ => to_one(step, i, parcel, allies, by, dose),
    };
    // However many it helped, it helped once.
    if parcel.heal.is_some() || !parcel.shields.is_empty() {
        step.supported[i] += helped.min(dose.0);
    }
}

/// The whole of it for everyone near. Returns how much of it helped someone other than `i`.
fn to_all<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    allies: Allies,
    by: Source,
    (uses, dealt, found): (f64, f64, f64),
) -> f64 {
    let near = reached(step, i, allies);
    // It goes off once for everyone, and whoever is out of the fight just then sees a shield run
    // out unused. What is healed is still there when they come back.
    let fighting = 1.0 / step.roster.stretch;
    let mut helped = 0.0;
    for (j, near) in step.roster.team(step.roster.side(i)).zip(near) {
        if near > 0.0 && (allies.pick == AllyPick::All || j != i) {
            let spent = if j == i { 1.0 } else { fighting };
            put(step, i, j, parcel, by, (uses * near, dealt * near, spent, found));
            helped += if j == i { 0.0 } else { uses * near };
        }
    }
    helped
}

/// How much each of the team of `i` is where it goes.
fn reached<L: Ledger>(step: &Step<L>, i: usize, allies: Allies) -> [f64; MAX_SIDE] {
    let near = |zone| within(step.roster, step.board, step.view, i, zone);
    let mut reached = allies.zone.map_or([1.0; MAX_SIDE], near);
    // Whoever is alone with an enemy gets nothing from the others, and gives them nothing.
    let open = apart::shut_off(step.roster, step.board, i, step.dt);
    reached.iter_mut().zip(open).for_each(|(reached, open)| *reached *= open);
    reached
}

/// Split among those it is best spent on. Returns how much of it helped someone other than `i`.
fn to_one<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    allies: Allies,
    by: Source,
    (uses, dealt, found): (f64, f64, f64),
) -> f64 {
    let near = reached(step, i, allies);
    let states = &step.board.state;
    let (weights, there) = likings(step.roster, states, step.view, (i, allies.pick), &near);
    let presence = if allies.sure { 1.0 } else { there };
    let liked = weights.map(|weight| weight * presence);
    // Distance only says whom it prefers: who is alone with an enemy cannot be had at all.
    let open = apart::shut_off(step.roster, step.board, i, step.dt);
    let parts = reachable(liked, &open);
    let mut helped = 0.0;
    for (&weight, j) in parts.iter().zip(step.roster.team(step.roster.side(i))) {
        let part = uses * weight;
        if part > 0.0 {
            put(step, i, j, parcel, by, (part, dealt * weight, 1.0, found));
            helped += if j == i { 0.0 } else { part };
        }
    }
    // With no ally left, or none to be reached, the part of one is nobody's, unless the caster could
    // have had it.
    let unreached: f64 = liked.iter().zip(parts).map(|(liked, part)| liked - part).sum();
    let kept = 1.0 - presence + unreached;
    if kept > 0.0 && allies.pick.or_caster() {
        put(step, i, i, parcel, by, (uses * kept, dealt * kept, 1.0, found));
    }
    helped
}

/// What each of the team takes of `parts`: no more than it can be reached. `likings` splits the whole
/// among whoever there is, so the only one would take all of it however seldom it is open.
pub(crate) fn reachable(parts: [f64; MAX_SIDE], open: &[f64; MAX_SIDE]) -> [f64; MAX_SIDE] {
    std::array::from_fn(|k| parts[k].min(open[k]))
}

/// How something for one ally is split among the team of `i` by whom it is best spent on, and how
/// much of anyone there is to take it. `i` itself is among them only if the pick says so, and the
/// others by how `near` they are to where it goes.
pub(crate) fn likings(
    roster: &Roster,
    states: &[State; MAX_UNITS],
    views: &[View; MAX_UNITS],
    (i, pick): (usize, AllyPick),
    near: &[f64; MAX_SIDE],
) -> ([f64; MAX_SIDE], f64) {
    let mut weights = [0.0; MAX_SIDE];
    let (mut total, mut there) = (0.0, 0.0);
    let team = roster.team(roster.side(i)).zip(near);
    for (slot, (j, near)) in weights.iter_mut().zip(team) {
        if j == i && pick != AllyPick::NeediestOrCaster {
            continue;
        }
        let (view, unit) = (&views[j], &roster.units[j]);
        let threat = || (unit.threat.iter().sum::<f64>() + 1.0) / 100.0;
        let liking = match pick {
            AllyPick::Strongest | AllyPick::StrongestOrCaster => threat().powi(2),
            AllyPick::StrongestInDanger | AllyPick::StrongestInDangerOrCaster => {
                let hurt = states[j].felt.damage * SOON / unit.stats.health;
                threat().powi(2) * (CALM + hurt.min(1.0))
            }
            AllyPick::Weakest => threat().powi(-2),
            _ => (CALM + view.need).powi(4),
        };
        // One with a hair of health left is gone in nearly all of the fights: nothing of note is
        // spent on it.
        let helped = view.helped * (1.0 - view.egg);
        *slot = liking * helped * helped * near;
        total += *slot;
        there += helped;
    }
    if total <= 0.0 {
        return ([0.0; MAX_SIDE], 0.0);
    }
    if matches!(pick, AllyPick::Neediest | AllyPick::NeediestOrCaster) {
        total = halfway(&mut weights, total, &views[roster.team(roster.side(i))]);
    }
    weights.iter_mut().for_each(|weight| *weight /= total);
    (weights, f64::min(there, 1.0))
}

/// By need once half of the step's healing has come. By that of its beginning, whoever was a little
/// worse off would get all of it, and the others all of the next. Returns the new total.
fn halfway(weights: &mut [f64; MAX_SIDE], total: f64, views: &[View]) -> f64 {
    for (weight, view) in weights.iter_mut().zip(views) {
        let need = (CALM + view.need) * total;
        // As many times as fast as the need, for the weight is its fourth power.
        *weight *= need / (need + 4.0 * view.eased * *weight);
    }
    weights.iter().sum()
}
