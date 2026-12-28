//! The ally a fighter is bound to: whose damage it takes on, and off whose damage it heals.

use super::aid::likings;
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
    let mut bound = if matches!(pick, AllyPick::All | AllyPick::Others) {
        open
    } else {
        // Picked before the fight: one that strays is not swapped for one that stayed.
        let states = &step.board.state;
        let (weights, there) = likings(step.roster, states, step.view, (i, pick), &open);
        weights.map(|weight| weight * there)
    };
    // The only one to pick is picked whole however seldom it is open: it holds no more than that.
    bound
        .iter_mut()
        .zip(near.into_iter().zip(open))
        .for_each(|(bound, (near, open))| *bound = bound.min(open) * near);
    bound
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
