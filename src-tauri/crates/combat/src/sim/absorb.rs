//! Damage on its way to health: moved to a protector, taken by barriers and shields, put off.

use super::aid::likings;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::ledger::Ledger;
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
            likings(roster, &step.board.state, step.view, protector, pick).0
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
    let inbox = step.inbox[j];
    let state = &mut step.board.state[j];
    // A shield cast during the step already stands against its damage.
    let new: f64 = inbox.shield.iter().sum();
    if new > 0.0 {
        state.shields.add(&inbox.shield, inbox.shield_weight / new);
    }
    let ward: f64 = inbox.ward.iter().sum();
    if ward > 0.0 {
        state.wards.add(&inbox.ward, inbox.ward_weight / ward);
    }
    let incoming: f64 = inbox.damage.iter().sum();
    debug_assert!(incoming.is_finite(), "damage must stay finite");
    // By the second, so that what counts as being hurt does not depend on how long the step is.
    state.felt.damage = incoming / dt;
    state.felt.magic = inbox.magic.min(incoming) / dt;
    state.felt.attacks = inbox.attack_damage.iter().sum::<f64>() / dt;
    state.felt.shield = new + ward;
    let mut credit = [0.0; MAX_SIDE];
    let magic = inbox.magic.min(incoming);
    let stood = magic.min(state.magic_barrier);
    state.magic_barrier -= stood;
    let warded = stood + state.wards.absorb(magic - stood, &mut credit);
    let barred = (incoming - warded).min(state.barrier);
    state.barrier -= barred;
    let shielded = state
        .shields
        .absorb(incoming - warded - barred, &mut credit);
    let absorbed = warded + barred + shielded;
    tally.prevented[j] += stood + barred;
    // Used before it fades: a shield under fire is spent as fast as it arrives.
    state.shields.fade(dt);
    state.wards.fade(dt);
    for (slot, part) in credit.iter().take(team.len()).enumerate() {
        tally.prevented[team.start + slot] += part;
    }
    let full = (step.roster.units[j].stats.health + state.extra) * state.up;
    state.pool += absorbed / full.max(1.0e-9);
    let mut left = (incoming - absorbed).max(0.0);
    // What was put off earlier comes due before this step's share joins it.
    let due = state.deferred.tick(dt);
    if let Some((share, seconds)) = step.roster.units[j].defense.defer {
        state.deferred.add(left * share, seconds);
        left -= left * share;
    }
    into[j] = left + due;
    tally.taken[j] += absorbed;
}
