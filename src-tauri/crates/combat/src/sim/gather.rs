//! A channel that deals its damage in one blow: once it is over, or as soon as it is broken, for as
//! much of it as had gone by.

use super::blow::{kept, Blow};
use super::constants::MAX_SIDE;
use super::deliver::strikes;
use super::ledger::Ledger;
use super::step::Step;

/// The uses of one slot that landed together, on their way to their blow. It keeps a clock of its
/// own: what trickles back of a slow cooldown starts others, and holds none of this one back.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Gathering {
    slot: usize,
    /// When the channel is over.
    due: f64,
    /// Up to when it has been counted, and for how many of the seconds until then its caster was
    /// there to channel it.
    seen: f64,
    had: f64,
    /// The hits on each enemy still to be let off.
    on: [f64; MAX_SIDE],
}

pub(crate) fn begin<L: Ledger>(step: &mut Step<L>, (i, slot): (usize, usize), on: [f64; MAX_SIDE]) {
    let cast = &step.roster.units[i].casts[slot];
    // It began when it was cast, before whatever it took to land.
    let gathering = Gathering {
        slot,
        due: step.time - cast.lands_after + cast.lasts,
        seen: step.time,
        had: cast.lands_after,
        on,
    };
    step.board.memory[i].gathering.push(gathering);
}

/// Counts the step, and lets off the blows that are due by its end.
pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize) {
    if step.board.memory[i].gathering.is_empty() {
        return;
    }
    let end = step.time + 0.5 * step.dt;
    let state = &step.board.state[i];
    // Whoever fell is not channeling any longer.
    let up = if state.health > 0.0 { state.up } else { 0.0 };
    let mut all = std::mem::take(&mut step.board.memory[i].gathering);
    all.retain_mut(|one| {
        let now = end.min(one.due);
        one.had += (now - one.seen).max(0.0) * up;
        one.seen = one.seen.max(now);
        let over = one.due <= end;
        if over {
            blow(step, i, one, 1.0);
        }
        !over
    });
    step.board.memory[i].gathering = all;
}

/// Lets off what `slot` had gathered, in the `lost` share of the fights in which it was just broken.
pub(crate) fn broken<L: Ledger>(step: &mut Step<L>, (i, slot): (usize, usize), lost: f64) {
    let mut all = std::mem::take(&mut step.board.memory[i].gathering);
    for one in all.iter_mut().filter(|one| one.slot == slot) {
        blow(step, i, one, lost);
        one.on = one.on.map(|hit| hit * (1.0 - lost));
    }
    step.board.memory[i].gathering = all;
}

fn blow<L: Ledger>(step: &mut Step<L>, i: usize, one: &Gathering, of: f64) {
    let roster = step.roster;
    let cast = &roster.units[i].casts[one.slot];
    // Never more than the whole of it, so breaking it never gives more than letting it run.
    let gone = (one.had / cast.lasts.max(f64::MIN_POSITIVE)).min(1.0);
    let mut on = one.on.map(|hit| hit * of * gone);
    let first = step.aim[i].first;
    // Whoever died meanwhile is not there to be hit.
    for (k, hit) in on.iter_mut().enumerate().take(step.aim[i].count) {
        if step.view[first + k].health <= 0.0 {
            *hit = 0.0;
        }
    }
    step.caught(i, &mut on);
    let kept = kept(cast, &step.aim[i], cast.crowd(roster.crowd));
    let blow = Blow::of(&kept).stealing(cast.life_steal);
    strikes(step, i, &cast.payload.now, &on, blow, cast.by);
}
