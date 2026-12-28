//! Mana and energy a champion's own kit gives back, on whatever sets it off.

use combat::{Aim, AllyPick, Delivery, Effect, Event, Formula, Hitters, Packet, PacketEffect};
use gamedata::kit::{Ability, Kit, Mechanic, Slot};

use super::event;
use crate::context::Ctx;
use crate::formula::{lower, scaled, sum};
use crate::guess;
use crate::kit::{hits, price};
use crate::words;

pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let Mechanic::Restores { slot, on, amount, of_missing, per_enemy, of_cost, woven, share, every, over, ally, nth } =
        mechanic
    else {
        return Vec::new();
    };
    // One reserve stands for both, and without one there is nothing to fill.
    let nothing = !(ctx.who.uses_mana || ctx.who.uses_energy);
    if nothing || (*ally && ctx.who.alone) {
        return Vec::new();
    }
    let mut given = lower(ctx, amount, rank);
    if *of_missing {
        given = scaled(given, ctx.stats().mana * guess::MANA_MISSING / 100.0);
    }
    if let Some((of, part)) = of_cost {
        let cost = cost(ctx, kit, *of);
        // A part of nothing says the value is itself the share of the cost, which climbs with the rank.
        given = if *part > 0.0 { sum(given, Formula::flat(cost * part)) } else { scaled(given, cost) };
    }
    let mut often = if *woven { share * guess::WOVEN } else { *share };
    let event = event(ctx, on);
    // Not whoever falls: whoever the key itself finishes.
    if event == Event::Takedown && key(kit, *slot).is_some_and(|key| key.own_blow) {
        often *= guess::OWN_BLOW;
    }
    let delivery = if *over > 0.0 { Delivery::OverTime { seconds: *over } } else { Delivery::Instant };
    let aim = if *ally { Aim::Ally(AllyPick::Strongest) } else { Aim::Caster };
    let packet = Packet { effect: PacketEffect::Mana, amount: scaled(given, often), delivery, aim, crit: false };
    let event = match (event, *nth) {
        (_, Some((takes, within))) => {
            let counted = words::counted(&ctx.who.casts, on);
            Event::Nth { counted, by: Hitters::Holder, every: takes, within, rest: 0.0 }
        }
        (Event::Counted(counted), None) if !*per_enemy => Event::Landed(counted),
        (event, None) => event,
    };
    hits::whenever(event, *every, vec![packet]).into_iter().collect()
}

/// What one use of the key takes, at the rank it has.
fn cost(ctx: &Ctx, kit: &Kit, slot: Slot) -> f64 {
    key(kit, slot).map_or(0.0, |sheet| price::reserve(sheet, ctx.who.rank(slot).max(1)))
}

fn key(kit: &Kit, slot: Slot) -> Option<&Ability> {
    kit.abilities.iter().find(|ability| ability.slot == slot && ability.form.is_none())
}
