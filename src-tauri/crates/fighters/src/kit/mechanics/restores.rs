//! Mana and energy a champion's own kit gives back, on whatever sets it off.

use combat::{Aim, AllyPick, Delivery, Effect, Event, Formula, Packet, PacketEffect};
use gamedata::kit::{Kit, Mechanic, Slot};

use super::event;
use crate::context::Ctx;
use crate::formula::{lower, scaled, sum};
use crate::guess;
use crate::kit::{hits, price};

pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    let Mechanic::Restores { on, amount, of_missing, per_enemy, of_cost, woven, share, every, over, ally, .. } = mechanic else {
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
    if let Some((slot, part)) = of_cost {
        given = sum(given, Formula::flat(cost(ctx, kit, *slot) * part));
    }
    let often = if *woven { share * guess::WOVEN } else { *share };
    let delivery = if *over > 0.0 { Delivery::OverTime { seconds: *over } } else { Delivery::Instant };
    let aim = if *ally { Aim::Ally(AllyPick::Strongest) } else { Aim::Caster };
    let packet = Packet { effect: PacketEffect::Mana, amount: scaled(given, often), delivery, aim, crit: false };
    let event = event(ctx, on);
    let event = match event {
        Event::Counted(counted) if !*per_enemy => Event::Landed(counted),
        event => event,
    };
    hits::whenever(event, *every, vec![packet]).into_iter().collect()
}

/// What one use of the key takes, at the rank it has.
fn cost(ctx: &Ctx, kit: &Kit, slot: Slot) -> f64 {
    let sheet = kit.abilities.iter().find(|ability| ability.slot == slot && ability.form.is_none());
    sheet.map_or(0.0, |sheet| price::reserve(sheet, ctx.who.rank(slot).max(1)))
}
