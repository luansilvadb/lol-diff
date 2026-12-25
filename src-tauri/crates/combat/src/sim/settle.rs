//! Everything aimed at one team during the step lands at once: shields, then health and healing
//! netted over the same seconds, then whatever happens as health gets low.

use super::constants::{MAX_SIDE, MAX_UNITS};
use super::ledger::Ledger;
use super::mend::mend;
use super::spill::spill;
use super::statuses;
use super::step::Step;
use super::tally::Tally;
use super::thresholds::cross;

/// Returns the damage that went past the team's last point of health.
pub(crate) fn settle<L: Ledger>(step: &mut Step<L>, side: usize, tally: &mut Tally) -> f64 {
    let roster = step.roster;
    let team = roster.team(side);
    let first = team.start;
    let dt = step.dt;
    let mut reached = [0.0; MAX_UNITS];
    let mut through = [0.0; MAX_UNITS];
    for j in team.clone() {
        statuses::pass(step, j);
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
            tally.prevented[first + slot] += part;
        }
        through[j] = (incoming - absorbed).max(0.0);
        tally.taken[j] += absorbed;

        mend(step, j, &inbox, through[j], tally, &mut reached[j]);
    }
    let excess = land(step, side, &through, &mut reached);
    for j in team {
        let inbox = step.inbox[j];
        let state = &mut step.board.state[j];
        let lost = through[j].min(state.health);
        state.health = reached[j].max(0.0);
        tally.taken[j] += lost;
        tally.prevented[j] += inbox.blocked;
        let incoming: f64 = inbox.damage.iter().sum();
        let applied = if incoming > 0.0 {
            ((incoming - through[j] + lost) / incoming).min(1.0)
        } else {
            0.0
        };
        let mut caps = [0.0; MAX_SIDE];
        for (a, i) in roster.foes(j).enumerate() {
            caps[a] = roster.units[i].offense.shred.2;
            tally.dealt[i] += inbox.damage[a] * applied;
        }
        statuses::receive(step, j, &inbox, &caps);
    }
    excess
}

/// Thresholds and overkill feed each other: damage past a line or past death moves to others,
/// who may cross a line of their own. Returns what found no one to land on.
fn land<L: Ledger>(
    step: &mut Step<L>,
    side: usize,
    through: &[f64; MAX_UNITS],
    reached: &mut [f64; MAX_UNITS],
) -> f64 {
    let team = step.roster.team(side);
    // What each one was still there to be hit with.
    let mut within = *through;
    let mut excess = 0.0;
    for _ in 0..3 {
        let mut passed = excess;
        for j in team.clone() {
            let before = step.board.state[j].health;
            let past = cross(step, j, before, &mut reached[j]);
            if past > 0.0 {
                within[j] = 0.0;
                passed += past;
            }
        }
        excess = 0.0;
        if passed <= 0.0 && team.clone().all(|j| reached[j] >= 0.0) {
            break;
        }
        excess = spill(team.clone(), &within, reached, passed);
    }
    excess
}

/// Life steal is taken off basic attacks and omnivamp off everything, both after mitigation.
/// <https://wiki.leagueoflegends.com/en-us/Life_steal>
/// <https://wiki.leagueoflegends.com/en-us/Vamp>
pub(crate) fn leech<L: Ledger>(step: &Step<L>, tally: &mut Tally) {
    let roster = step.roster;
    for (i, unit) in roster.units.iter().enumerate() {
        let (steal, vamp) = (unit.stats.life_steal, unit.stats.omnivamp);
        if steal <= 0.0 && vamp <= 0.0 {
            continue;
        }
        let a = roster.local(i);
        tally.leech[i] = roster
            .foes(i)
            .map(|j| steal * step.inbox[j].attack_damage[a] + vamp * step.inbox[j].damage[a])
            .sum();
    }
}
