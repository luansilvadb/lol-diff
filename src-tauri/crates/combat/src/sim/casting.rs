//! Abilities as tanks: each refills with its cooldown and pours out while the fighter can use it.
//! A use comes out over a short window, so a hair more haste or health never moves a whole burst
//! from one side of a death to the other.

use super::release::release;
use super::smooth::covered;
use super::turn::{Step, Turn};

/// Most abilities and actives one fighter can bring.
pub(crate) const MAX_CASTS: usize = 12;

#[derive(Clone, Copy)]
pub(crate) struct Spent {
    /// Time the casting took away from basic attacks.
    pub seconds: f64,
    pub uses: f64,
}

/// `need` says how much the allies are hurting, which is what heals and shields wait for.
pub(crate) fn cast(step: &mut Step, turn: &mut Turn, need: f64) -> Spent {
    let roster = step.roster;
    let casts = &roster.units[turn.i].casts;
    let state = &mut step.board.state[turn.i];
    let memory = &mut step.board.memory[turn.i];
    let dt = turn.dt;
    let able = turn.free * (1.0 - covered(state.silence, dt));

    let mut wants = [0.0; MAX_CASTS];
    let (mut seconds, mut mana) = (0.0, 0.0);
    for ((want, cast), mem) in wants.iter_mut().zip(casts).zip(&mut memory.casts) {
        mem.charge = (mem.charge + cast.recharge * dt).min(cast.stored);
        let gate = if cast.offensive {
            turn.foes.available(cast.range)
        } else {
            need
        };
        // The gate limits the flow, not the amount stored, or the step length would change how
        // fast a half-open gate drains the tank.
        *want = mem.charge.min(gate * able * dt / cast.window);
        seconds += *want * cast.cast_time;
        mana += *want * cast.mana_cost;
    }
    // Neither the time of the step nor the mana can be overspent: everything shrinks together.
    let mut scale: f64 = 1.0;
    if seconds > dt * turn.free {
        scale = scale.min(dt * turn.free / seconds);
    }
    if mana > state.mana {
        scale = scale.min(state.mana / mana);
    }
    state.mana = (state.mana - mana * scale).max(0.0);

    let mut spent = Spent {
        seconds: seconds * scale,
        uses: 0.0,
    };
    for (c, want) in wants.iter().enumerate().take(casts.len()) {
        let uses = want * scale;
        if uses > 0.0 {
            step.board.memory[turn.i].casts[c].charge -= uses;
            spent.uses += uses;
            release(step, turn, c, uses);
        }
    }
    spent
}
