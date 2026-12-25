//! One fighter's step: cast, attack, stack and walk, all from the same frozen picture.

use super::attacking::attack;
use super::casting::cast;
use super::constants::{MAX_SIDE, TRIGGER_BAND};
use super::foes::look_at;
use super::lingering::{after_cast, burn};
use super::movement::walk;
use super::odds;
use super::smooth::{covered, ramp};
use super::turn::{Step, Turn};
use crate::model::amount::Gained;

/// `ready` is the share of the step left after the side's reaction delay. Returns the new position.
pub(crate) fn act(step: &mut Step, i: usize, time: f64, dt: f64, ready: f64) -> f64 {
    let roster = step.roster;
    let unit = &roster.units[i];
    let view = step.picture.view[i];
    let mut foes = look_at(roster, step.picture, i);
    odds::fill(roster, step.board, step.picture, i, time, &mut foes);

    let state = &mut step.board.state[i];
    // Regeneration is quoted per 5 seconds: <https://wiki.leagueoflegends.com/en-us/Mana_regeneration>
    state.mana = (state.mana + unit.stats.mana_per_5 / 5.0 * dt).min(unit.stats.mana);
    let stunned = covered(state.stun, dt);
    let mut turn = Turn {
        i,
        local: roster.local(i),
        dt,
        free: view.alive * (1.0 - view.hidden) * ready * (1.0 - stunned),
        foes,
        gained: Gained {
            ad: view.bonus.attack_damage,
            ap: view.bonus.ability_power,
            stacks: step.board.memory[i].stacks.iter().sum(),
        },
        landed: [0.0; MAX_SIDE],
        dash: 0.0,
    };

    burn(step, &turn);
    // The dead only leave burns behind; skipping the rest changes nothing and saves time.
    if view.alive <= 0.0 {
        return view.x;
    }
    let need = team_need(step, i);
    let spent = cast(step, &mut turn, need);
    after_cast(step, &mut turn, spent.uses);
    let seconds = (dt * turn.free - spent.seconds).max(0.0);
    let swings = attack(step, &mut turn, seconds);

    for (now, stack) in step.board.memory[i]
        .stacks
        .iter_mut()
        .zip(&unit.perks.stacks)
    {
        let gain = stack.per_attack * swings + stack.per_second * dt * turn.free;
        *now = (*now + gain).min(stack.max);
    }
    execute(step, &turn);
    walk(step, &turn, time)
}

/// How much the allies are hurting: heals and shields wait for it.
fn team_need(step: &Step, i: usize) -> f64 {
    let missing = step
        .roster
        .team(step.roster.side(i))
        .map(|j| (1.0 - step.picture.view[j].share) * step.picture.view[j].open)
        .fold(0.0, f64::max);
    ramp(missing, 0.0, 0.1)
}

/// Enemies hit while under the line lose what they have left.
fn execute(step: &mut Step, turn: &Turn) {
    let line = step.roster.units[turn.i].perks.execute_below;
    if line <= 0.0 {
        return;
    }
    for k in 0..turn.foes.count {
        let j = turn.foes.first + k;
        let view = &step.picture.view[j];
        let under = ramp(line + TRIGGER_BAND - view.share, 0.0, TRIGGER_BAND);
        let hit = (turn.landed[k] * 4.0).min(1.0);
        step.inbox[j].damage[turn.local] += view.health * under * hit;
    }
}
