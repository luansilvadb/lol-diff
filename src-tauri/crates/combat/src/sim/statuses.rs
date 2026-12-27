//! Time passing over one fighter, then what was just put on it.

use super::constants::MAX_SIDE;
use super::inbox::Grant;
use super::ledger::Ledger;
use super::smooth::refreshed;
use super::state::{SLOW, WOUND};
use super::step::Step;
use super::{apart, sleep};
use crate::input::StateKind;

pub(crate) fn pass<L: Ledger>(step: &mut Step<L>, j: usize) {
    let dt = step.dt;
    let state = &mut step.board.state[j];
    // What is owed is given back only once it is there to act.
    let there = (dt - state.kinds.left[StateKind::Stasis as usize]).max(0.0);
    state.owed = (state.owed - there).max(0.0);
    state.holds.pass(dt);
    sleep::wake(state, &step.inbox[j], step.roster.units[j].stats.health);
    state.stopped = step.inbox[j].stopped.min(1.0);
    state.kinds.pass(dt);
    state.shred.pass(0.0);
    state.unveil(&step.inbox[j].veil);
    if state.kinds.left[StateKind::Stasis as usize] <= 0.0 {
        (state.stayed, state.shelter) = (0.0, 0.0);
    }
}

/// `shred_caps` is the most stacks each enemy can put here.
pub(crate) fn receive<L: Ledger>(step: &mut Step<L>, j: usize, shred_caps: &[f64; MAX_SIDE]) {
    let inbox = &step.inbox[j];
    let state = &mut step.board.state[j];
    let held = state.slowed().max(0.0);
    if inbox.holds[SLOW] > 0.0 {
        state.slow_share =
            (state.slow_share * held + inbox.slow_weight) / (held + inbox.holds[SLOW]);
    }
    let mut held = inbox.holds;
    // A new slow or wound refreshes the longest instead of piling up.
    for (n, longest) in [(SLOW, inbox.slow_longest), (WOUND, inbox.wound_longest)] {
        held[n] = held[n].min((longest - state.holds.left[n]).max(0.0));
    }
    state.holds.put_all(&held);
    let mut shred = inbox.shred;
    for (a, hits) in shred.iter_mut().enumerate() {
        *hits = hits.min(shred_caps[a] - state.shred.left[a]);
    }
    state.shred.put_all(&shred);
}

/// Modifiers and states granted during the step, once everyone has acted.
pub(crate) fn granted<L: Ledger>(step: &mut Step<L>) {
    let dt = step.dt;
    step.board.mods.pass(dt);
    apart::pass(step.roster, step.board, dt);
    for n in 0..step.grants.len() {
        match step.grants[n] {
            Grant::Mod {
                to,
                id,
                size,
                times,
            } => {
                let id = usize::from(id);
                let mods = &mut step.board.mods;
                mods.put((to, id), &step.roster.mods[id], (size, times), dt);
            }
            Grant::State {
                to,
                kind,
                seconds,
                times,
            } => {
                let state = &mut step.board.state[to];
                match kind {
                    StateKind::SpellShield => state.veil(times),
                    StateKind::Stasis => (state.stayed, state.shelter) = (0.0, 0.0),
                    _ => {}
                }
                // Casts come in fractions, so the time of each must add up.
                let left = state.kinds.left[kind as usize];
                let more = refreshed(left, seconds, times, dt) - left;
                state.kinds.put(kind as usize, more);
            }
            Grant::Cleanse {
                to,
                airborne,
                times,
            } => {
                let state = &mut step.board.state[to];
                let left = 1.0 - times.min(1.0);
                let [stun, in_the_air, others @ .., _wound] = &mut state.holds.left;
                others.iter_mut().for_each(|seconds| *seconds *= left);
                *stun *= left;
                if airborne {
                    *in_the_air *= left;
                } else {
                    *stun += *in_the_air * (1.0 - left);
                }
            }
            Grant::Refund {
                to,
                abilities,
                share,
                amount,
                times,
            } => {
                let unit = &step.roster.units[to];
                for (c, cast) in unit.casts.iter().enumerate().take(unit.keyed) {
                    if abilities & (1 << c) == 0 {
                        continue;
                    }
                    let refill = &mut step.board.memory[to].casts[c].refill;
                    if share {
                        refill.hurry_part(amount.min(1.0) * times.min(1.0));
                    } else {
                        refill.hurry(amount * times * cast.recharge);
                    }
                }
            }
            Grant::Isolate {
                by,
                to,
                seconds,
                times,
            } => {
                let (roster, board) = (step.roster, &mut *step.board);
                apart::part(roster, board, (by, to), (seconds, times), dt);
            }
            Grant::ClearDeferred { to, times } => {
                step.board.state[to].deferred.uses *= 1.0 - times.min(1.0);
            }
        }
    }
    step.grants.clear();
}
