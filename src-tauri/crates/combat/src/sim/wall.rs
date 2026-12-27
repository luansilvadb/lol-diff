//! Projectiles that a wall stops on their way. Attacks from afar meet it in `coef`; a blade, or what
//! opens right where the enemy stands, never does.

use super::constants::MAX_SIDE;
use super::ledger::Ledger;
use super::step::Step;
use crate::model::cast::Cast;

/// Takes off `on` what of `cast` flies at someone behind a wall.
#[inline]
pub(crate) fn stop<L: Ledger>(step: &Step<L>, i: usize, cast: &Cast, on: &mut [f64; MAX_SIDE]) {
    if !cast.flies {
        return;
    }
    let aim = &step.aim[i];
    for (k, hit) in on.iter_mut().enumerate().take(aim.count) {
        *hit *= 1.0 - step.view[aim.first + k].walled;
    }
}
