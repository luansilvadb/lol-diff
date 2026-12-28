//! The ally a fighter is bound to: whose damage it takes on, and off whose damage it heals.

use super::aid::{likings, reachable};
use super::apart;
use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::near::tethered;
use super::put::power;
use super::release::dealt_by;
use super::step::Step;
use super::tally::Tally;
use crate::input::AllyPick;

/// How much of each one of the team the bond of `i` holds: the ones picked, while they are
/// `within` of it. A fight does not know how far apart two of a team are but by how far each one
/// stands from the enemy, which is what every other reach to an ally goes by.
pub(crate) fn bound_to<L: Ledger>(
    step: &Step<L>,
    i: usize,
    pick: AllyPick,
    within: f64,
) -> [f64; MAX_SIDE] {
    let near = tethered(step.roster, step.board, step.view, i, within);
    // Whoever is alone with an enemy is not there to be bound to, nor binds anyone.
    let open = apart::shut_off(step.roster, step.board, i, step.dt);
    let picked = if matches!(pick, AllyPick::All | AllyPick::Others) {
        open
    } else {
        // Picked before the fight: one that strays or is left alone is not swapped for another.
        let states = &step.board.state;
        let anyone = [1.0; MAX_SIDE];
        let (weights, there) = likings(step.roster, states, step.view, (i, pick), &anyone);
        weights.map(|weight| weight * there)
    };
    let mut bound = reachable(picked, &open);
    let team = step.roster.team(step.roster.side(i));
    let holder = alive(step, i);
    bound
        .iter_mut()
        .zip(team.zip(near))
        .for_each(|(bound, (j, near))| *bound *= near * alive(step, j) * holder);
    bound
}

/// A bond holds between the living: neither the dead, whatever they still do, nor an egg.
fn alive<L: Ledger>(step: &Step<L>, i: usize) -> f64 {
    if step.board.state[i].health > 0.0 {
        1.0 - step.view[i].egg
    } else {
        0.0
    }
}

/// Healing off what the bound ally deals, which flows as life steal does: none of it waits for
/// health to be missing.
pub(crate) fn drain<L: Ledger>(step: &Step<L>, tally: &mut Tally) {
    let roster = step.roster;
    for (i, unit) in roster.units.iter().enumerate() {
        let Some((share, pick, within)) = unit.defense.ally_vamp else {
            continue;
        };
        let team = roster.team(roster.side(i));
        let theirs: f64 = team
            .zip(bound_to(step, i, pick, within))
            .filter(|&(j, bound)| j != i && bound > 0.0)
            .map(|(j, bound)| bound * dealt_by(step, j))
            .sum();
        tally.leech[i] += share * theirs * power(step, i, i);
    }
}
