//! How the hits on an enemy are counted: on each one apart, and more than one for a key that lands
//! several times.

use combat::{Effect, Rule};
use gamedata::kit::{Slot, Trigger};

use super::cooldown;
use crate::context::{Casts, Ctx};

/// Whether each enemy has a count of its own: what is counted lands on somebody.
pub(crate) fn counts_each(counted: &[Trigger]) -> bool {
    counted.iter().any(|trigger| matches!(trigger, Trigger::Attack | Trigger::Hit(_) | Trigger::AbilityHit))
}

/// The keys that stand more than once in `counted`: each landing leaves that many.
pub(crate) fn repeated(casts: &Casts, counted: &[Trigger]) -> Vec<Effect> {
    let every = u8::from(counted.contains(&Trigger::AbilityHit));
    let times = |slot: Slot| every + counted.iter().filter(|trigger| **trigger == Trigger::Hit(slot)).count() as u8;
    let keys = [Slot::Q, Slot::W, Slot::E, Slot::R].map(|slot| (casts.of(slot), f64::from(times(slot))));
    let more = keys.into_iter().filter(|(abilities, times)| *abilities != 0 && *times > 1.0);
    more.map(|(abilities, hits)| Effect::Rule(Rule::HitsMore { abilities, hits })).collect()
}

/// The share of the hits left when a target cannot be counted on again for `wait` seconds.
pub(crate) fn spaced(ctx: &Ctx, counted: &[Trigger], every: u8, wait: f64) -> f64 {
    if wait <= 0.0 {
        return 1.0;
    }
    let takes = f64::from(every) / cooldown::rate(ctx, counted).max(0.1);
    takes / takes.max(wait)
}
