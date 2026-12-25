//! What `uses` of one ability do: damage now, damage to come, empowered attacks, control, aid.

use super::aid::give;
use super::constants::MAX_SIDE;
use super::marks::{control, mark};
use super::spread::spread;
use super::strike::volley;
use super::turn::{Step, Turn};

pub(crate) fn release(step: &mut Step, turn: &mut Turn, c: usize, uses: f64) {
    let roster = step.roster;
    let cast = &roster.units[turn.i].casts[c];
    let hits = spread(&turn.foes, cast.range, cast.area);
    volley(step, turn, &cast.damage, &hits, uses, false);

    let memory = &mut step.board.memory[turn.i].casts[c];
    if cast.over_seconds > 0.0 {
        let burning = memory.burning + uses;
        memory.burn_left = (memory.burn_left * memory.burning + cast.over_seconds * uses) / burning;
        memory.burning = burning;
    }
    memory.empowered += uses * cast.attacks;
    // Uses spread over the step have, on average, ticked for half of it already.
    if cast.over_seconds > 0.0 {
        let ticked = uses * (0.5 * turn.dt / cast.over_seconds).min(1.0);
        memory.burning -= ticked;
        volley(step, turn, &cast.over_time, &hits, ticked, false);
    }

    let mut landed = [0.0; MAX_SIDE];
    for (k, hit) in hits.iter().enumerate().take(turn.foes.count) {
        landed[k] = hit * uses;
        turn.landed[k] += landed[k];
    }
    control(step, turn, cast, &landed);
    mark(step, turn, &landed);

    give(step, turn, cast, uses);
    turn.dash += uses * cast.dash;
}
