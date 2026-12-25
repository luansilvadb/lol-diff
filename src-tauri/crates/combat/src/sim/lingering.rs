//! Damage that follows an earlier cast: damage over time and after-cast effects.

use super::marks::mark;
use super::spread::spread;
use super::strike::volley;
use super::turn::{Step, Turn};

/// Far enough to reach anyone: what is already on a target does not care about range.
const ANYWHERE: f64 = 1.0e6;

/// Burns keep going even while the caster is stunned or dead.
pub(crate) fn burn(step: &mut Step, turn: &Turn) {
    let roster = step.roster;
    for (c, cast) in roster.units[turn.i].casts.iter().enumerate() {
        let memory = &mut step.board.memory[turn.i].casts[c];
        if memory.burning <= 0.0 {
            continue;
        }
        let part = memory.burning * (turn.dt / memory.burn_left).min(1.0);
        memory.burning -= part;
        memory.burn_left = (memory.burn_left - turn.dt).max(0.0);
        let hits = spread(&turn.foes, ANYWHERE, cast.area);
        let part = part * step.picture.team_alive[step.roster.side(turn.i)];
        volley(step, turn, &cast.over_time, &hits, part, false);
    }
}

/// After-cast effects spend their own charge on the casts of this step.
pub(crate) fn after_cast(step: &mut Step, turn: &mut Turn, uses: f64) {
    let roster = step.roster;
    for (p, proc) in roster.units[turn.i].perks.after_cast.iter().enumerate() {
        let charge = &mut step.board.memory[turn.i].procs[p];
        *charge = (*charge + proc.recharge * turn.dt).min(1.0);
        let fired = charge.min(uses);
        if fired <= 0.0 {
            continue;
        }
        *charge -= fired;
        let mut hits = spread(&turn.foes, ANYWHERE, 1.0);
        hits.iter_mut().for_each(|hit| *hit *= fired);
        volley(step, turn, &proc.damage, &hits, 1.0, false);
        for (total, hit) in turn.landed.iter_mut().zip(hits) {
            *total += hit;
        }
        mark(step, turn, &hits);
    }
}
