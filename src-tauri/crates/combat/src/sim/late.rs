//! What takes a while to land after it was used.

use super::constants::MAX_SIDE;
use super::events::Events;
use super::ledger::Ledger;
use super::release::land;
use super::step::Step;

/// The uses of one slot during one step, which land over as long a time, later.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Late {
    slot: usize,
    /// When the first of them lands and over how many seconds they all do.
    from: f64,
    over: f64,
    landed: f64,
    uses: f64,
    on: [f64; MAX_SIDE],
    /// How much its caster still made of a use when it did.
    out: f64,
}

impl Late {
    /// Leaves `part` of what `slot` has on its way.
    pub fn cut(&mut self, slot: usize, part: f64) {
        if self.slot == slot {
            self.uses *= part;
            self.on = self.on.map(|hit| hit * part);
        }
    }
}

/// Keeps what takes longer than what is left of the step, and lands the rest at once: a long step
/// would hold back even what takes no time to speak of.
pub(crate) fn wait<L: Ledger>(
    step: &mut Step<L>,
    (i, slot): (usize, usize),
    uses: f64,
    on: [f64; MAX_SIDE],
    events: Option<&mut Events>,
) {
    let after = step.roster.units[i].casts[slot].lands_after;
    let (over, out) = (step.dt, step.view[i].out);
    let landed = (1.0 - after / over).max(0.0);
    if landed > 0.0 {
        let sooner = on.map(|hit| hit * landed);
        land(step, (i, slot), uses * landed, sooner, events);
    }
    step.board.memory[i].late.push(Late {
        slot,
        from: step.time - 0.5 * over + after,
        over,
        landed,
        uses,
        on,
        out,
    });
}

/// Lands what was on its way and is due by the end of this step.
pub(crate) fn run<L: Ledger>(step: &mut Step<L>, i: usize, events: &mut Events) {
    if step.board.memory[i].late.is_empty() {
        return;
    }
    let end = step.time + 0.5 * step.dt;
    let mut late = std::mem::take(&mut step.board.memory[i].late);
    let first = step.aim[i].first;
    let out = step.view[i].out;
    for one in &mut late {
        let due = ((end - one.from) / one.over).clamp(0.0, 1.0);
        let part = due - one.landed;
        if part <= 0.0 {
            continue;
        }
        one.landed = due;
        // Whatever became of the caster since, this has left its hands.
        let part = part * one.out / out;
        let mut on = one.on.map(|hit| hit * part);
        // Whoever died meanwhile is not there to be hit.
        for (k, hit) in on.iter_mut().enumerate().take(step.aim[i].count) {
            if step.view[first + k].health <= 0.0 {
                *hit = 0.0;
            }
        }
        step.caught(i, &mut on);
        land(step, (i, one.slot), one.uses * part, on, Some(events));
    }
    late.retain(|one| one.landed < 1.0);
    step.board.memory[i].late = late;
}
