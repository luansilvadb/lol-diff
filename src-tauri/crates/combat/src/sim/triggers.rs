//! Effects that happen once, as health gets low. Each comes in over a thin band of health, so one
//! more point of health never switches a whole shield or stasis on or off.

use super::constants::{MAX_SIDE, TRIGGER_BAND};
use super::smooth::ramp;
use super::statuses;
use super::turn::Step;
use crate::model::amount::Gained;
use crate::model::perks::Trigger;

/// How much more of `trigger` happens now that health is heading to `health`.
fn advance(done: &mut f64, trigger: &Trigger, health: f64, max: f64) -> f64 {
    let now = ramp(
        trigger.below + TRIGGER_BAND - health / max,
        0.0,
        TRIGGER_BAND,
    );
    let more = (now - *done).max(0.0);
    *done = done.max(now);
    more
}

/// Lifelines and stasis of fighter `j`, about to take `damage`. Returns the instant heal of the
/// lifelines and the damage the stasis avoids.
pub(crate) fn before_damage(step: &mut Step, j: usize, damage: f64) -> (f64, f64) {
    let unit = &step.roster.units[j];
    let local = step.roster.local(j);
    let max = unit.stats.health;
    let state = &mut step.board.state[j];
    let memory = &mut step.board.memory[j];
    let gained = Gained {
        stacks: memory.stacks.iter().sum(),
        ..Gained::default()
    };
    let mut heal = 0.0;
    for (done, line) in memory.lifelines.iter_mut().zip(&unit.perks.lifelines) {
        let heading = state.health + state.shield.iter().sum::<f64>() - damage;
        let more = advance(done, &line.trigger, heading, max);
        if more > 0.0 {
            let power = 1.0 + unit.stats.heal_shield_power;
            let value = |amount: &crate::model::amount::Amount| {
                amount.resolve(&gained).on(max, state.health) * more * power
            };
            heal += value(&line.heal);
            let mut given = [0.0; MAX_SIDE];
            given[local] = value(&line.shield);
            statuses::shield(state, &given, line.trigger.seconds);
        }
    }
    let mut avoided = 0.0;
    let shields: f64 = state.shield.iter().sum();
    for (done, trigger) in memory.stasis.iter_mut().zip(&unit.perks.stasis) {
        let heading = state.health + shields - damage;
        let more = advance(done, trigger, heading, max);
        if more > 0.0 {
            state.stasis_left += more * trigger.seconds;
            // Nothing past the line lands on someone already untouchable.
            let room = (state.health - trigger.below * max).max(0.0) + shields;
            avoided += more * (damage - avoided - room).max(0.0);
        }
    }
    (heal, avoided)
}

/// Starts the way back for a fighter that just died.
pub(crate) fn after_damage(step: &mut Step, j: usize) {
    let unit = &step.roster.units[j];
    let Some((trigger, share)) = unit.perks.revive else {
        return;
    };
    let max = unit.stats.health;
    let state = &mut step.board.state[j];
    let done = &mut step.board.memory[j].revived;
    let before = *done;
    let more = advance(done, &trigger, state.health, max);
    if more > 0.0 {
        state.revive_health += more * share * max;
        state.revive_left = (state.revive_left * before + trigger.seconds * more) / *done;
    }
}
