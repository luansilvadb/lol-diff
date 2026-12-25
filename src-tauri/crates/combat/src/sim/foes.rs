//! Who a fighter is hitting. There is no chosen target: the fighter's output is split over the
//! enemies by how reachable and how worth it each one is, so no small change flips a choice.

use super::constants::{FOCUS_REACH, FOCUS_THREAT, FRONT_REACH, MAX_SIDE, REACH_BAND};
use super::roster::Roster;
use super::smooth::ramp;
use super::view::Picture;

/// The enemies as one attacker sees them. Indices are local to the enemy team.
#[derive(Clone, Copy, Default)]
pub(crate) struct Foes {
    pub first: usize,
    pub count: usize,
    /// Share of the attention. Adds up to 1, or to less when nobody can fully be targeted.
    pub share: [f64; MAX_SIDE],
    pub distance: [f64; MAX_SIDE],
    /// How much of each can be hit at all.
    pub open: [f64; MAX_SIDE],
    pub physical: [f64; MAX_SIDE],
    pub magic: [f64; MAX_SIDE],
    pub amp: [f64; MAX_SIDE],
}

pub(crate) fn look_at(roster: &Roster, picture: &Picture, i: usize) -> Foes {
    let range = roster.units[i].range;
    let team = roster.foes(i);
    let mut foes = Foes {
        first: team.start,
        count: team.len(),
        ..Foes::default()
    };
    let x = picture.view[i].middle;
    let (mut total, mut targets) = (0.0, 0.0);
    for (k, j) in team.enumerate() {
        let view = &picture.view[j];
        let distance = (view.middle - x).abs();
        // Beyond range a target fades fast; within it, the one in the way still draws more.
        let near = 1.0
            / ((1.0 + (distance - range).max(0.0) / FOCUS_REACH) * (1.0 + distance / FRONT_REACH));
        let threat: f64 = roster.units[j].threat.iter().sum();
        // Those that deal damage and those already hurt are worth more.
        let worth = 1.0 + 2.0 * threat / (threat + FOCUS_THREAT) + ramp(1.0 - view.share, 0.0, 1.0);
        let pull = near * near * worth;
        foes.distance[k] = distance;
        foes.open[k] = view.open;
        foes.share[k] = pull * pull * view.open;
        total += foes.share[k];
        targets += view.open;
    }
    if total > 0.0 {
        // Without the cap a sole, barely targetable enemy would draw everything.
        let presence = f64::min(targets, 1.0);
        foes.share
            .iter_mut()
            .for_each(|share| *share *= presence / total);
    }
    foes
}

impl Foes {
    /// How much of an action with this range can land on enemy `k`.
    #[inline]
    pub fn reach(&self, k: usize, range: f64) -> f64 {
        ramp(range + REACH_BAND - self.distance[k], 0.0, REACH_BAND)
    }

    /// How much there is to hit within `range`, up to 1. Attention only splits what is in
    /// reach, so reaching farther never takes hits away from those already in range.
    pub fn available(&self, range: f64) -> f64 {
        (0..self.count)
            .map(|k| self.open[k] * self.reach(k, range))
            .sum::<f64>()
            .min(1.0)
    }
}
