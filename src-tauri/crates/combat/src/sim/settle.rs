//! Everything aimed at one team during the step lands at once: shields, then health and healing
//! netted over the same seconds, then whatever happens as health gets low.

use super::absorb::{self, redirect};
use super::constants::{MAX_SIDE, MAX_UNITS};
use super::ledger::Ledger;
use super::mend::mend;
use super::spill::{pass_on, spill, Over};
use super::statuses;
use super::step::Step;
use super::tally::Tally;
use super::thresholds::cross;

/// Returns the damage that went past the team's last point of health.
pub(crate) fn settle<L: Ledger>(step: &mut Step<L>, side: usize, tally: &mut Tally) -> f64 {
    let roster = step.roster;
    let team = roster.team(side);
    let mut reached = [0.0; MAX_UNITS];
    let mut through = [0.0; MAX_UNITS];
    redirect(step, side);
    for j in team.clone() {
        statuses::pass(step, j);
        absorb::through(step, side, j, tally, &mut through);
        let inbox = step.inbox[j];
        mend(step, j, &inbox, through[j], tally, &mut reached[j]);
        let state = &mut step.board.state[j];
        state.mana = (state.mana + inbox.mana).min(roster.units[j].stats.mana);
    }
    let excess = land(step, side, &through, &mut reached);
    for j in team {
        let inbox = step.inbox[j];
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
        let applied = if incoming > 0.0 {
            ((incoming - through[j] + lost) / incoming).min(1.0)
        } else {
            0.0
        };
        let mut caps = [0.0; MAX_SIDE];
        for (a, i) in roster.foes(j).enumerate() {
            caps[a] = roster.units[i].offense.most_shred();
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
    // What each one was still there to be hit with, and how much of it can go to someone else.
    let mut within = *through;
    let mut loose = [0.0; MAX_UNITS];
    for j in team.clone() {
        let inbox = &step.inbox[j];
        let incoming: f64 = inbox.damage.iter().sum();
        if incoming > 0.0 {
            loose[j] = (1.0 - inbox.stays / incoming).clamp(0.0, 1.0);
        }
    }
    let mut wasted = [0.0; MAX_UNITS];
    let mut excess = 0.0;
    for _ in 0..3 {
        let mut passed = excess;
        for j in team.clone() {
            let before = step.board.state[j].health;
            let crossed = cross(step, j, before, &mut reached[j]);
            within[j] *= 1.0 - crossed.away;
            pass_on(
                team.clone(),
                (j, crossed.late * loose[j]),
                &within,
                step.inbox,
            );
            passed += crossed.passed * loose[j];
        }
        excess = 0.0;
        if passed <= 0.0 && team.clone().all(|j| reached[j] >= 0.0) {
            break;
        }
        let over = Over {
            incoming: &within,
            loose: &loose,
            passed,
        };
        excess = spill(team.clone(), over, reached, &mut wasted);
    }
    // Whoever the last spill took down still has its lines to cross.
    let mut alive = 0.0;
    let mut spare = f64::INFINITY;
    for j in team {
        let before = step.board.state[j].health;
        if reached[j] <= 0.0 {
            excess += cross(step, j, before, &mut reached[j]).passed;
        }
        if before > 0.0 {
            alive += before;
            spare = spare.min(wasted[j] / before);
        }
    }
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
