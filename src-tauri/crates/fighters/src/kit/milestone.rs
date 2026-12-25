//! What a champion has for good once a count kept over the match is high enough.

use combat::{Aim, Effect, PacketEffect};
use gamedata::kit::{Kit, Mechanic, When};

use super::hits::{self, Way};
use super::{boost, control};
use crate::context::Ctx;
use crate::guess;

pub(super) fn reached(ctx: &Ctx, name: &str, at: u16) -> bool {
    ctx.who.count(name).is_some_and(|count| count >= f64::from(at))
}

/// Adds it to the key it belongs to.
pub(super) fn on_key(ctx: &Ctx, _kit: &Kit, mechanic: &Mechanic, way: &Way, out: &mut combat::Ability) {
    let Mechanic::Milestone { name, at, slot: Some(slot), hits, controls, boosts, charges, .. } = mechanic else {
        return;
    };
    if !reached(ctx, name, *at) {
        return;
    }
    let from = format!("{slot:?}");
    for hit in hits {
        let packet = hits::packet(ctx, hit, way, 1.0);
        if hit.when == When::AtBest {
            // It takes the place of the key's own.
            out.packets.retain(|own| own.effect != packet.effect);
        }
        out.packets.push(packet);
    }
    control::held(ctx, &from, controls, way.rank).join(out);
    let lasts = way.seconds.unwrap_or(guess::LASTING_SECONDS);
    for raised in boosts {
        let seconds = boost::seconds(ctx, raised.duration.as_ref(), way.rank, lasts);
        out.packets.extend(boost::timed(ctx, &from, raised, way.rank, seconds));
    }
    out.charges = charges.unwrap_or(out.charges);
}

/// The part that belongs to no key, or that finishes off whoever a key hits.
pub(super) fn effects(ctx: &Ctx, mechanic: &Mechanic) -> Vec<Effect> {
    let Mechanic::Milestone { name, at, slot, hits, boosts, execute_below, .. } = mechanic else {
        return Vec::new();
    };
    if !reached(ctx, name, *at) {
        return Vec::new();
    }
    let mut out = Vec::new();
    if let (Some(below), Some(slot)) = (execute_below, slot) {
        if let Some(ability) = ctx.who.casts.index(*slot) {
            out.push(Effect::Execute { below: *below, ability: Some(ability) });
        }
    }
    if slot.is_none() {
        let strikes = hits::strikes(ctx, hits, 1, 1.0);
        out.extend(strikes.into_iter().map(|strike| Effect::OnHit { kind: strike.kind, damage: strike.damage }));
        let for_good = boosts.iter().filter_map(|raised| boost::timed(ctx, "passive", raised, 1, guess::WHOLE_FIGHT));
        let packets = for_good.filter(|p| p.aim == Aim::Caster && matches!(p.effect, PacketEffect::Boost { .. }));
        out.extend(hits::whenever(combat::Event::Start, 0.0, packets.collect()));
    }
    out
}
