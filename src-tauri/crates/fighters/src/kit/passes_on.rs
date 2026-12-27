//! Time the passive gives back to the keys, and what makes a key come back that is not a cast.

use combat::{Counted, Effect, Event};
use gamedata::gear::Refunded;
use gamedata::kit::{Ability, Kit, Mechanic, Trigger};

use super::keys::Key;
use super::mechanics::event;
use super::refunds::give_back;
use super::{cast, hits};
use crate::context::Ctx;
use crate::formula::scaled;
use crate::guess;

/// What the passive takes off the keys' cooldowns. Its own is the business of what has it.
pub(super) fn effects(ctx: &Ctx, sheet: &Ability) -> Vec<Effect> {
    let mut out = Vec::new();
    for back in sheet.refunds.iter().filter(|back| back.refund.what != Refunded::Itself) {
        let Some(mut packet) = give_back(ctx, &back.refund, ctx.who.rank(sheet.slot), 0) else { continue };
        let (on, wait) = match (back.on, sheet.empowered) {
            // Only the attacks a cast empowers do it: so many for each cast, once they are made.
            (Trigger::Attack, Some(by_cast)) => {
                let attacks = f64::from(by_cast.attacks);
                packet.amount = scaled(packet.amount, attacks);
                (Event::Cast(ctx.who.casts.own()), attacks / ctx.stats().attack_speed.max(0.2))
            }
            (on, _) => (event(ctx, &[on]), 0.0),
        };
        out.extend(hits::whenever(on, wait, vec![packet]));
    }
    out
}

/// When something other than its use brings `key` back, how long that takes to matter again and in
/// how many of the times it does.
pub(super) fn comes(ctx: &Ctx, kit: &Kit, key: &Key, on: Trigger) -> (Event, f64, f64) {
    let thrown = |slot| {
        kit.mechanics.iter().find_map(|mechanic| match mechanic {
            Mechanic::Boomerang { slot: of, held, flight_seconds } if *of == slot => {
                Some(flight_seconds / f64::from((*held).max(1)))
            }
            _ => None,
        })
    };
    match on {
        // A weapon that comes back is caught after each attack that throws it, not when it is taken
        // up; and nobody uses the key again before what it gives is over.
        Trigger::Hit(slot) if thrown(slot).is_some() => {
            let lasts = cast::way(ctx, kit, key).seconds.unwrap_or(0.0);
            (Event::Counted(Counted::ATTACKS), thrown(slot).unwrap_or(0.0).max(lasts), guess::CAUGHT)
        }
        // Not whoever falls: whoever the key itself finishes.
        Trigger::Takedown if key.sheet.own_blow => (Event::Takedown, 0.0, guess::OWN_BLOW),
        _ => (event(ctx, &[on]), 0.0, 1.0),
    }
}
