//! Damage on its way to health: moved to a protector, taken by barriers and shields, put off.

use super::aid::likings;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::ledger::Ledger;
use super::smooth::{paid, Bounds};
use super::step::Step;
use super::tally::Tally;
use crate::input::AllyPick;

/// A protector takes its share of what was aimed at the others.
pub(crate) fn redirect<L: Ledger>(step: &mut Step<L>, side: usize) {
    let roster = step.roster;
    let team = roster.team(side);
    for protector in team.clone() {
        let Some((share, pick)) = roster.units[protector].defense.redirect else {
            continue;
        };
        if step.board.state[protector].health <= 0.0 {
            continue;
        }
        let everyone = matches!(pick, AllyPick::All | AllyPick::Others);
        let bound = if everyone {
            [1.0; MAX_SIDE]
        } else {
            let (states, near) = (&step.board.state, [1.0; MAX_SIDE]);
            let (weights, there) = likings(roster, states, step.view, (protector, pick), &near);
            weights.map(|weight| weight * there)
        };
        for (j, bound) in team.clone().zip(bound) {
            let taken = share * bound;
            if j == protector || taken <= 0.0 {
                continue;
            }
            let from = step.inbox[j];
            let total: f64 = from.damage.iter().sum();
            if total <= 0.0 {
                continue;
            }
            let inbox = &mut step.inbox[j];
            let keep = 1.0 - taken;
            inbox.damage.iter_mut().for_each(|damage| *damage *= keep);
            inbox.attack_damage.iter_mut().for_each(|hit| *hit *= keep);
            inbox.magic *= keep;
            inbox.stays *= keep;
            let onto = &mut step.inbox[protector];
            for (slot, damage) in onto.damage.iter_mut().zip(from.damage) {
                *slot += damage * taken;
            }
            for (slot, hit) in onto.attack_damage.iter_mut().zip(from.attack_damage) {
                *slot += hit * taken;
            }
            onto.magic += from.magic * taken;
            onto.stays += from.stays * taken;
        }
    }
}

/// What of the damage on `j` gets past its barriers and shields this step, with what was put off
/// earlier coming due.
pub(crate) fn through<L: Ledger>(
    step: &mut Step<L>,
    side: usize,
    j: usize,
    tally: &mut Tally,
    into: &mut [f64; MAX_UNITS],
) {
    let dt = step.dt;
    let team = step.roster.team(side);
    let inbox = &step.inbox[j];
    let state = &mut step.board.state[j];
    // A shield cast during the step already stands against its damage.
    let incoming: f64 = inbox.damage.iter().sum();
    let magic = inbox.magic.at_most(incoming);
    // By the second, so that what counts as being hurt does not depend on how long the step is.
    let by_second = 1.0 / dt;
    state.felt.damage = incoming * by_second;
    state.felt.magic = magic * by_second;
    state.felt.attacks = inbox.attack_damage.iter().sum::<f64>() * by_second;
    state.felt.shielded = inbox.shielded;
    state.felt.landing = inbox.veil.landing * by_second;
    let mut credit = [0.0; MAX_SIDE];
    let stood = magic.at_most(state.magic_barrier);
    state.magic_barrier -= stood;
    let warded = stood + {
        let magic = magic - stood;
        state.wards.stand(&inbox.ward, magic, dt, &mut credit)
    };
    let barred = (incoming - warded).at_most(state.barrier);
    state.barrier -= barred;
    let past = incoming - warded - barred;
    let shielded = state.shields.stand(&inbox.shield, past, dt, &mut credit);
    let absorbed = warded + barred + shielded;
    tally.prevented[j] += stood + barred;
    for (slot, part) in credit.iter().take(team.len()).enumerate() {
        tally.prevented[team.start + slot] += part;
    }
    let full = (step.roster.units[j].stats.health + state.extra) * state.up;
    state.pool += absorbed / full.at_least(1.0e-9);
    let mut left = (incoming - absorbed).at_least(0.0);
    // What was put off earlier comes due before this step's share joins it.
    let due = state.deferred.tick(dt);
    if let Some((share, seconds)) = step.roster.units[j].defense.defer {
        let (part, after) = paid(seconds, dt);
        let later = left * share * (1.0 - part);
        state.deferred.add(later, after);
        left -= later;
    }
    into[j] = left + due;
    tally.taken[j] += absorbed;
}
