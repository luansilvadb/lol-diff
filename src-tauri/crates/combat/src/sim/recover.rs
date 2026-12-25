//! Healing, netted against the step's damage: both flow during the same seconds, so a fighter
//! that heals as fast as it is hurt stays up no matter how long the step is.

use super::smooth::{covered, ramp};
use super::tally::Tally;
use super::triggers::after_damage;
use super::turn::Step;
use crate::rules::sustain::wounded;

pub(crate) fn recover(step: &mut Step, dt: f64, tally: &mut Tally) {
    for (i, unit) in step.roster.units.iter().enumerate() {
        let heals = step.inbox[i].heal;
        let own = unit.stats.health_per_5 / 5.0 * dt + tally.leech[i];
        let offered = own + heals.iter().sum::<f64>();
        let max = unit.stats.health;
        let state = &mut step.board.state[i];
        // The dead are not healed back.
        let living = ramp(state.health / max, 0.0, 0.01);
        let cut = wounded(covered(state.wounded_left, dt));
        let reached = tally.reached[i];
        // Healing past full health is lost.
        // `max` first: `min` ignores a NaN, which would turn a broken sum into a full heal.
        let got = (offered * cut * living)
            .max(0.0)
            .min((max - reached).max(0.0));
        tally.reached[i] = reached + got;
        state.health = (reached + got).clamp(0.0, max);
        state.healing = got / dt;
        after_damage(step, i);

        if offered > 0.0 {
            let per_point = got / offered;
            tally.prevented[i] += own * per_point;
            let allies = step.roster.team(step.roster.side(i)).start;
            for (g, heal) in heals.iter().enumerate() {
                if *heal > 0.0 {
                    tally.prevented[allies + g] += heal * per_point;
                }
            }
        }
    }
}
