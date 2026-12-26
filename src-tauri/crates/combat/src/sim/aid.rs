//! Which allies a friendly parcel goes to.

use super::constants::{MAX_SIDE, MAX_UNITS};
use super::ledger::Ledger;
use super::put::put;
use super::roster::Roster;
use super::state::State;
use super::step::Step;
use super::view::View;
use crate::input::AllyPick;
use crate::model::cast::{Allies, Zone};
use crate::model::geometry::beside;
use crate::model::parcel::Parcel;
use crate::outcome::Source;

/// Share of its walk by which someone in a fight moves off a spot it has no reason to leave.
const DRIFT: f64 = 0.35;
/// Seconds of the damage it is taking that count as an ally already being in danger.
const SOON: f64 = 3.0;
/// How much farther an enemy that is barely there counts as standing.
const ABSENT: f64 = 2000.0;

pub(crate) fn to_allies<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    allies: Allies,
    by: Source,
    (uses, dealt): (f64, f64),
) {
    let helped = match allies.pick {
        AllyPick::All | AllyPick::Others => to_all(step, i, parcel, allies, by, (uses, dealt)),
        pick => to_one(step, i, parcel, pick, by, (uses, dealt)),
    };
    // However many it helped, it helped once.
    if parcel.heal.is_some() || !parcel.shields.is_empty() {
        step.supported[i] += helped.min(uses);
    }
}

/// The whole of it for everyone near. Returns how much of it helped someone other than `i`.
fn to_all<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    allies: Allies,
    by: Source,
    (uses, dealt): (f64, f64),
) -> f64 {
    let near = match allies.zone {
        Some(zone) => within(step, i, zone),
        None => [1.0; MAX_SIDE],
    };
    // It goes off once for everyone, and whoever is out of the fight just then sees a shield run
    // out unused. What is healed is still there when they come back.
    let fighting = 1.0 / step.roster.stretch;
    let mut helped = 0.0;
    for (j, near) in step.roster.team(step.roster.side(i)).zip(near) {
        if near > 0.0 && (allies.pick == AllyPick::All || j != i) {
            let spent = if j == i { 1.0 } else { fighting };
            put(step, i, j, parcel, by, (uses * near, dealt * near, spent));
            helped += if j == i { 0.0 } else { uses * near };
        }
    }
    helped
}

/// Split among those it is best spent on. Returns how much of it helped someone other than `i`.
fn to_one<L: Ledger>(
    step: &mut Step<L>,
    i: usize,
    parcel: &Parcel,
    pick: AllyPick,
    by: Source,
    (uses, dealt): (f64, f64),
) -> f64 {
    let (weights, presence) = likings(step.roster, &step.board.state, step.view, i, pick);
    let mut helped = 0.0;
    for (weight, j) in weights.iter().zip(step.roster.team(step.roster.side(i))) {
        let part = uses * weight;
        if part > 0.0 {
            put(step, i, j, parcel, by, (part, dealt * weight, 1.0));
            helped += if j == i { 0.0 } else { part };
        }
    }
    // The caster takes what there is no ally to take.
    let kept = 1.0 - presence;
    if kept > 0.0 {
        put(step, i, i, parcel, by, (uses * kept, dealt * kept, 1.0));
    }
    helped
}

/// How something for one ally is split among the team of `i` by whom it is best spent on, and how
/// much of it there is someone to take. `i` itself is among them only if the pick says so.
pub(crate) fn likings(
    roster: &Roster,
    states: &[State; MAX_UNITS],
    views: &[View; MAX_UNITS],
    i: usize,
    pick: AllyPick,
) -> ([f64; MAX_SIDE], f64) {
    let mut weights = [0.0; MAX_SIDE];
    let (mut total, mut there) = (0.0, 0.0);
    for (slot, j) in weights.iter_mut().zip(roster.team(roster.side(i))) {
        if j == i && pick != AllyPick::NeediestOrCaster {
            continue;
        }
        let (view, unit) = (&views[j], &roster.units[j]);
        let threat = (unit.threat.iter().sum::<f64>() + 1.0) / 100.0;
        let liking = match pick {
            AllyPick::Strongest => threat.powi(2),
            AllyPick::StrongestInDanger => {
                let hurt = states[j].felt.damage * SOON / unit.stats.health;
                threat.powi(2) * (0.05 + hurt.min(1.0))
            }
            AllyPick::Weakest => threat.powi(-2),
            _ => (0.05 + view.missing).powi(4),
        };
        // One with a hair of health left is gone in nearly all of the fights: nothing of note is
        // spent on it.
        *slot = liking * view.helped * view.helped;
        total += *slot;
        there += view.helped;
    }
    if total <= 0.0 {
        return ([0.0; MAX_SIDE], 0.0);
    }
    let presence = f64::min(there, 1.0);
    weights.iter_mut().for_each(|w| *w *= presence / total);
    (weights, presence)
}

/// How much of an area's use gets to each ally of `i`: by how far apart they stand, and by the
/// time it gives them to be somewhere else.
fn within<L: Ledger>(step: &Step<L>, i: usize, zone: Zone) -> [f64; MAX_SIDE] {
    let team = step.roster.team(step.roster.side(i));
    let depths = depths(step, i);
    let own = depths[step.roster.local(i)];
    let centre = match zone.range {
        None => own,
        // Put down where most of those who need it are, as far as it can be thrown.
        Some(range) => {
            let (mut sum, mut all) = (0.0, 0.0);
            for (depth, j) in depths.iter().zip(team.clone()) {
                let need = step.view[j].helped * (0.1 + step.view[j].missing);
                sum += need * depth;
                all += need;
            }
            let best = if all > 0.0 { sum / all } else { own };
            best.clamp(own - range, own + range)
        }
    };
    let mut near = [0.0; MAX_SIDE];
    for ((near, depth), j) in near.iter_mut().zip(depths).zip(team) {
        let caster = j == i && zone.range.is_none();
        let gone = if caster {
            0.0
        } else {
            DRIFT * step.view[j].speed * zone.delay / zone.radius.max(1.0)
        };
        let reached = if caster {
            1.0
        } else {
            beside(zone.radius, (depth - centre).abs())
        };
        *near = reached / (1.0 + gone * gone);
    }
    near
}

/// How far each member of the team of `i` stands from the enemy closest to it. Two of a team are
/// at least as far apart as their depths are.
fn depths<L: Ledger>(step: &Step<L>, i: usize) -> [f64; MAX_SIDE] {
    let side = step.roster.side(i);
    let mut depths = [0.0; MAX_SIDE];
    for (a, depth) in depths
        .iter_mut()
        .enumerate()
        .take(step.roster.team(side).len())
    {
        let closest = step.roster.foes(i).enumerate().map(|(b, j)| {
            let apart = if side == 0 {
                step.board.distance[a][b]
            } else {
                step.board.distance[b][a]
            };
            apart + ABSENT * (1.0 - step.view[j].weight.min(1.0))
        });
        *depth = closest.fold(f64::INFINITY, f64::min);
    }
    depths
}
