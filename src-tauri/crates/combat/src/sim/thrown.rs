//! What a use does to an enemy besides hurting and holding it: moves it, takes it away from everybody
//! else, destroys its shields.

use super::inbox::Grant;
use super::ledger::Ledger;
use super::smooth::Bounds;
use super::step::Step;
use crate::model::parcel::Parcel;

/// `times` of the parcel of `i` on enemy `to`, which it pulls and pushes by `lengths`.
#[inline]
pub(crate) fn onto<L: Ledger>(
    step: &mut Step<L>,
    (i, to): (usize, usize),
    parcel: &Parcel,
    lengths: [f64; 2],
    times: f64,
) {
    if lengths != [0.0; 2] {
        let part = times.at_most(1.0) * step.view[to].controllable;
        throw(step, i, to, lengths, part);
    }
    if parcel.isolates > 0.0 {
        step.grants.push(Grant::Isolate {
            by: i,
            to,
            seconds: parcel.isolates,
            times,
        });
    }
    if parcel.shatters > 0.0 {
        let left = 1.0 - parcel.shatters * times.at_most(1.0);
        let state = &mut step.board.state[to];
        state.shields.keep(left);
        state.wards.keep(left);
        state.barrier *= left;
        state.magic_barrier *= left;
    }
}

/// A team pulls an enemy in for those who cannot reach it yet, and pushes it off those it has come too
/// close to: past where each of them wants to stand it only moves for the others.
fn throw<L: Ledger>(step: &mut Step<L>, i: usize, to: usize, [pull, push]: [f64; 2], part: f64) {
    let (roster, k) = (step.roster, step.roster.local(to));
    for a in roster.team(roster.side(i)) {
        let stance = roster.units[a].stance + step.view[a].range;
        let past = step.aim[a].distance[k] - stance;
        let (closer, off) = (past.at_least(0.0), (-past).at_least(0.0));
        step.dash[a][k] += part * (pull.at_most(closer) - push.at_most(off));
    }
}
