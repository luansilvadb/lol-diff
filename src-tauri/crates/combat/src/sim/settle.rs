//! Everything aimed at one team during the step lands at once.

use super::constants::{MAX_SIDE, MAX_UNITS};
use super::smooth::covered;
use super::spill::spill;
use super::statuses;
use super::tally::Tally;
use super::triggers::before_damage;
use super::turn::Step;
use crate::rules::sustain::wounded;

pub(crate) fn settle(step: &mut Step, side: usize, dt: f64, tally: &mut Tally) {
    let team = step.roster.team(side);
    let mut left = [0.0; MAX_UNITS];
    for j in team.clone() {
        let state = &mut step.board.state[j];
        statuses::pass(state, dt);
        // A shield cast during the step already stands against its damage.
        let inbox = &step.inbox[j];
        let new: f64 = inbox.shield.iter().sum();
        if new > 0.0 {
            statuses::shield(state, &inbox.shield, inbox.shield_weight / new);
        }
        statuses::fade(state, 0.5 * dt);
        let standing = state.health + state.shield.iter().sum::<f64>() + state.healing * dt;
        left[j] = standing.max(0.0);
    }
    spill(step.inbox, team.clone(), &left);
    for j in team {
        land(step, j, dt, left[j], tally);
    }
}

fn land(step: &mut Step, j: usize, dt: f64, left: f64, tally: &mut Tally) {
    let inbox = step.inbox[j];
    let side = step.roster.side(j);
    let incoming: f64 = inbox.damage.iter().sum();
    debug_assert!(incoming.is_finite(), "damage must stay finite");
    let (heal, avoided) = before_damage(step, j, incoming);

    let allies = step.roster.team(side).start;
    let state = &mut step.board.state[j];
    let shields: f64 = state.shield.iter().sum();
    let absorbed = incoming.min(shields);
    if absorbed > 0.0 {
        for (g, shield) in state.shield.iter_mut().enumerate() {
            let part = absorbed * *shield / shields;
            if part > 0.0 {
                *shield = (*shield - part).max(0.0);
                tally.prevented[allies + g] += part;
            }
        }
    }
    statuses::fade(state, 0.5 * dt);
    let through = (incoming - absorbed - avoided).max(0.0);
    // Healing is netted against this later, so the health may dip below zero for now.
    tally.reached[j] = state.health + heal * wounded(covered(state.wounded_left, dt)) - through;

    let applied = absorbed + through.min((left - shields).max(0.0) + heal);
    let ratio = if incoming > 0.0 {
        applied / incoming
    } else {
        0.0
    };
    tally.taken[j] += applied;
    tally.prevented[j] += (inbox.blocked + avoided) * ratio;
    let mut caps = [0.0; MAX_SIDE];
    for (a, i) in step.roster.foes(j).enumerate() {
        let attacker = &step.roster.units[i];
        caps[a] = attacker.perks.shred_stacks;
        tally.dealt[i] += inbox.damage[a] * ratio;
        // Both are taken after mitigation: life steal from basic attacks, omnivamp from all.
        // <https://wiki.leagueoflegends.com/en-us/Life_steal>
        // <https://wiki.leagueoflegends.com/en-us/Vamp>
        tally.leech[i] += ratio
            * (attacker.stats.life_steal * inbox.attack_damage[a]
                + attacker.stats.omnivamp * inbox.damage[a]);
    }
    statuses::receive(&mut step.board.state[j], &inbox, &caps);
}
