//! What a champion has for good once a count kept over the match is high enough.

use combat::{Aim, Effect, PacketEffect, Rule};
use gamedata::kit::{Hit, Kit, Mechanic, When};

use super::hits::{self, Way};
use super::{boost, control, give_back};
use crate::context::Ctx;
use crate::formula::own;
use crate::guess;

pub(super) fn reached(ctx: &Ctx, name: &str, at: u16) -> bool {
    ctx.count(name).is_some_and(|count| count >= f64::from(at))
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
    gained(ctx, hits, way, out);
    control::held(ctx, &from, controls, way.rank).join(out);
    let lasts = way.seconds.unwrap_or(guess::LASTING_SECONDS);
    for raised in boosts {
        let seconds = boost::seconds(ctx, raised.duration.as_ref(), way.rank, lasts);
        out.packets.extend(boost::timed(ctx, &from, raised, way.rank, seconds));
    }
    out.charges = charges.unwrap_or(out.charges);
}

/// What the key also deals or gives from then on.
fn gained(ctx: &Ctx, hits: &[Hit], way: &Way, out: &mut combat::Ability) {
    for hit in hits {
        let packet = hits::packet(ctx, hit, way, 1.0);
        if hit.when == When::AtBest {
            // It takes the place of the key's own.
            out.packets.retain(|own| own.effect != packet.effect);
        }
        out.packets.push(packet);
    }
}

/// What a key has once a stat of the champion is high enough, by the items it holds.
pub(super) fn evolved(ctx: &Ctx, mechanic: &Mechanic, way: &Way, out: &mut combat::Ability) {
    let Mechanic::Evolves { slot, stat, at, hits, states, refunds, .. } = mechanic else { return };
    if own(&ctx.stats(), stat) < *at {
        return;
    }
    gained(ctx, hits, way, out);
    out.packets.extend(states.iter().filter_map(|s| boost::state(ctx, &format!("{slot:?}"), s, way.rank, way.seconds)));
    let itself = ctx.who.casts.of(*slot);
    out.packets.extend(refunds.iter().flat_map(|back| give_back(ctx, &back.refund, way.rank, itself)));
}

/// The marks an evolved key leaves on whoever it lands on.
pub(super) fn marks(ctx: &Ctx, mechanic: &Mechanic) -> Vec<Effect> {
    let Mechanic::Evolves { slot, stat, at, marks: Some(marks), .. } = mechanic else { return Vec::new() };
    let abilities = ctx.who.casts.of(*slot);
    if own(&ctx.stats(), stat) < *at || abilities == 0 {
        return Vec::new();
    }
    vec![Effect::Rule(Rule::HitsMore { abilities, hits: f64::from(*marks) })]
}

/// The part that belongs to no key, or that finishes off whoever a key hits.
pub(super) fn effects(ctx: &Ctx, mechanic: &Mechanic) -> Vec<Effect> {
    let Mechanic::Milestone { name, at, slot, hits, controls, boosts, execute_below, .. } = mechanic else {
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
        // A control of no key comes with every ability that hits.
        let mut crowd = combat::Ability { range: guess::FAR, ..Default::default() };
        control::held(ctx, "passive", controls, 1).join(&mut crowd);
        if !(crowd.controls.is_empty() && crowd.slows.is_empty()) {
            let hits = combat::Counted { attacks: false, abilities: ctx.who.casts.damaging };
            let (on, when) = (combat::Event::Counted(hits), Vec::new());
            out.push(Effect::Triggered { on, when, does: Box::new(crowd) });
        }
    }
    out
}
