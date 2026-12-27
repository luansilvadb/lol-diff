//! What cancels the next ability that lands on someone: a shield that stands until one does, and one
//! that was cast and runs out.

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::smooth::{covered, Bounds};
use super::state::State;
use super::step::Step;
use super::timers::Timers;
use crate::input::StateKind;

/// The abilities they can still cancel.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Veil {
    pub standing: f64,
    pub cast: Timers<1>,
}

/// What of the abilities of a step met them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Met {
    /// All that would have landed.
    pub landing: f64,
    standing: f64,
    cast: f64,
}

/// Takes the part of `uses` of an ability that spell shields cancel, and everything it carries, off
/// whoever holds one.
pub(crate) fn block<L: Ledger>(step: &mut Step<L>, i: usize, uses: f64, on: &mut [f64; MAX_SIDE]) {
    if !step.roster.veiled {
        return;
    }
    let (aim, dt) = (&step.aim[i], step.dt);
    for (k, hit) in on.iter_mut().enumerate().take(aim.count) {
        let landing = *hit * uses;
        if landing <= 0.0 {
            continue;
        }
        let to = aim.first + k;
        let (state, met) = (&step.board.state[to], &mut step.inbox[to].veil);
        met.landing += landing;
        // One of them cancels one ability of all the enemies', and nobody knows what the others are
        // casting: going by the last step, each loses its part.
        let all = landing.at_least(state.felt.landing * dt);
        let part = landing / all;
        let there = covered(state.kinds.left[StateKind::SpellShield as usize], dt);
        let cast = (all * there).at_most(state.veil.cast.left[0]).at_least(0.0);
        let standing = (all - cast).at_most(state.veil.standing);
        met.cast += cast * part;
        met.standing += standing * part;
        *hit *= 1.0 - (cast + standing) / all;
    }
}

impl State {
    /// Counts `times` more of those that last some seconds: together they cancel one at most.
    pub fn veil(&mut self, times: f64) {
        let had = self.veil.cast.left[0];
        self.veil.cast.put(0, (had + times).at_most(1.0) - had);
    }

    /// Takes off what `met` abilities, and what ran out by the end of the step.
    pub fn unveil(&mut self, met: &Met) {
        self.veil.standing = (self.veil.standing - met.standing).at_least(0.0);
        self.veil.cast.left[0] -= met.cast;
        let over = self.kinds.left[StateKind::SpellShield as usize] <= 0.0;
        self.veil.cast.pass(if over { f64::INFINITY } else { 0.0 });
    }
}
