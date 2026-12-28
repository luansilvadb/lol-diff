//! Everything aimed at one team during the step lands at once: shields, then health and healing
//! netted over the same seconds, then whatever happens as health gets low.

use super::absorb::{self, redirect};
use super::bond::drain;
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::gone::{hold_back, turned};
use super::gray;
use super::heals;
use super::ledger::Ledger;
use super::mend::{mend, soak};
use super::spill::{pass_on, spill, Aimed};
use super::statuses;
use super::step::Step;
use super::tally::Tally;
use super::thresholds::cross;

/// Damage too small to be part of anything: a share of it may no longer be a number.
const NOTHING: f64 = 1.0e-9;

/// Returns the damage that went past the team's last point of health.
pub(crate) fn settle<L: Ledger>(step: &mut Step<L>, side: usize, tally: &mut Tally) -> f64 {
    let roster = step.roster;
    let team = roster.team(side);
    let mut reached = [0.0; MAX_UNITS];
    let mut through = [0.0; MAX_UNITS];
    redirect(step, side);
    step.board.nursed[side] = 0.0;
    for j in team.clone() {
        absorb::through(step, side, j, tally, &mut through);
        let health = step.board.state[j].health;
        let paid = step.inbox[j].cost.min(health);
        gray::keep(step, j, (through[j].min(health), paid));
        mend(step, j, through[j], tally, &mut reached[j]);
        let state = &mut step.board.state[j];
        state.mana = (state.mana + step.inbox[j].mana).min(roster.units[j].stats.mana);
        // Whatever reads what is on it does so before: a step older, what lasts less than the step
        // would be over without ever having done anything.
        statuses::pass(step, j);
    }
    let excess = land(step, side, &mut reached, tally);
    for j in team {
        let inbox = &step.inbox[j];
        let state = &mut step.board.state[j];
        let lost = through[j].min(state.health);
        // A price in health is never the last point of it.
        let paid = inbox.cost.min((reached[j] - 1.0).max(0.0));
        let health = (reached[j] - paid).max(0.0);
        state.losing = (state.health - health).max(0.0) / step.dt;
        state.health = health;
        tally.taken[j] += lost;
        tally.prevented[j] += inbox.blocked;
        let incoming: f64 = inbox.damage.iter().sum();
        // Below zero when what was put off, and counted then, finds less health than it takes.
        let applied = if incoming > NOTHING {
            ((incoming - through[j] + lost) / incoming).min(1.0)
        } else {
            0.0
        };
        let mut caps = [0.0; MAX_SIDE];
        for (a, i) in roster.foes(j).enumerate() {
            caps[a] = roster.units[i].offense.most_shred;
            tally.dealt[i] += inbox.damage[a] * applied;
        }
        statuses::receive(step, j, &caps);
    }
    excess
}

/// Thresholds and overkill feed each other: damage past a line or past death moves to others,
/// who may cross a line of their own. Returns what found no one to land on.
fn land<L: Ledger>(
    step: &mut Step<L>,
    side: usize,
    reached: &mut [f64; MAX_UNITS],
    tally: &mut Tally,
) -> f64 {
    let team = step.roster.team(side);
    let mut aimed = Aimed::at(team.clone(), step.inbox);
    let typical = aimed.typical(team.clone());
    let mut wasted = [0.0; MAX_UNITS];
    let mut excess = 0.0;
    for _ in 0..3 {
        let mut passed = excess;
        for j in team.clone() {
            let before = step.board.state[j].health;
            let crossed = cross(step, j, before, &mut reached[j]);
            aimed.sent[j] *= 1.0 - crossed.away;
            let mut on = crossed.passed * aimed.loose[j] / aimed.soft[j];
            let gone = crossed.late.max(crossed.down);
            if gone > 0.0 {
                hold_back(step, j, gone);
            }
            if crossed.late > 0.0 {
                let most = on;
                on = on.min(crossed.late * turned(step, j, &aimed));
                let part = if most > 0.0 { on / most } else { 0.0 };
                let late = crossed.late * aimed.loose[j];
                pass_on(team.clone(), (j, late, part), &aimed.sent, step.inbox);
            }
            passed += on;
        }
        excess = 0.0;
        if passed <= 0.0 && team.clone().all(|j| reached[j] >= 0.0) {
            break;
        }
        let had = *reached;
        excess = spill(team.clone(), (&aimed, passed), reached, &mut wasted);
        for j in team.clone() {
            let extra = had[j].max(0.0) - reached[j];
            reached[j] += soak(step, j, extra, tally);
        }
    }
    // Whoever the last spill took down still has its lines to cross.
    let mut alive = 0.0;
    let mut spare = f64::INFINITY;
    for j in team {
        let before = step.board.state[j].health;
        if reached[j] <= 0.0 {
            excess += cross(step, j, before, &mut reached[j]).passed / aimed.soft[j];
        }
        if before > 0.0 {
            alive += before;
            spare = spare.min(wasted[j] / before);
        }
    }
    excess *= typical;
    // What was wasted on the one that lasted the longest also tells when the team was gone.
    if spare.is_finite() {
        excess += spare * alive;
    }
    excess
}

/// Life steal is taken off basic attacks and omnivamp off everything, both after mitigation.
/// <https://wiki.leagueoflegends.com/en-us/Life_steal>
/// <https://wiki.leagueoflegends.com/en-us/Vamp>
pub(crate) fn leech<L: Ledger>(step: &Step<L>, tally: &mut Tally) {
    let roster = step.roster;
    for (i, unit) in roster.units.iter().enumerate() {
        let gained = &step.view[i].bonus;
        let (steal, vamp) = (
            unit.stats.life_steal + gained.life_steal,
            unit.stats.omnivamp + gained.omnivamp,
        );
        let (abilities, applied) = (heals::drained(step, i), steal * step.abilities[i].stolen);
        if steal <= 0.0 && vamp <= 0.0 && abilities <= 0.0 {
            continue;
        }
        let a = roster.local(i);
        let dealt: f64 = roster
            .foes(i)
            .map(|j| steal * step.inbox[j].attack_damage[a] + vamp * step.inbox[j].damage[a])
            .sum();
        tally.leech[i] = dealt + applied + abilities;
    }
    drain(step, tally);
}
