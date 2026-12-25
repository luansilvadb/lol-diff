//! The passive half of a key: bonuses it gives with no end, there whether or not it is pressed.

use combat::{Aim, Effect, Event, PacketEffect};
use gamedata::kit::{Ability, Boost};

use super::passive::always;
use super::{boost, hits, keys::Key};
use crate::context::Ctx;
use crate::formula::{goes_with_health, number};
use crate::words;

/// Seconds between two looks at the health left, for what grows as it goes.
const LOOKS: f64 = 1.0;

/// Whether the bonus is there without the key: nothing says when it ends. In a second form it is
/// that form's, and ends with it.
pub(super) fn stays(sheet: &Ability, raised: &Boost) -> bool {
    raised.duration.is_none() && !raised.conditional && !raised.ally && sheet.form.is_none()
}

/// Whether it is one of the stats the champion brings to the fight.
pub(super) fn is_stat(raised: &Boost) -> bool {
    words::lasting(raised.stat).is_some() && !goes_with_health(&raised.amount)
}

/// What of it is no stat: a cut of the damage taken, and what follows the health left.
pub(super) fn effects(ctx: &Ctx, key: &Key) -> Vec<Effect> {
    let mut out = Vec::new();
    for raised in key.sheet.boosts.iter().filter(|raised| stays(key.sheet, raised) && !is_stat(raised)) {
        if words::lasting(raised.stat).is_none() {
            out.extend(always(ctx, raised.stat, number(ctx, &raised.amount, key.rank)));
            continue;
        }
        let from = format!("{:?}", key.slot);
        // The simulator sizes a bonus when it is given.
        let again = boost::own(ctx, &from, raised, key.rank, 1.5 * LOOKS);
        let again = again.filter(|p| p.aim == Aim::Caster && matches!(p.effect, PacketEffect::Boost { .. }));
        out.extend(hits::whenever(Event::Every, LOOKS, again.into_iter().collect()));
    }
    out
}
