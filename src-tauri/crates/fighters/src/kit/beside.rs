//! Who else is there when something lands: enemies beside the target, a target on its own, and what a
//! key that covers the whole map gets to.

use combat::{Aim, Condition, Effect, Event, NthBeside, Packet, PacketEffect, Shape};
use gamedata::kit::{Ability, Control, Hit, Kit, Mechanic, Slot, Target, Timing, Trigger};

use super::cast::targets;
use super::keys::Key;
use super::mechanics::{event, shortened};
use super::{control, hits, milestone, repeats};
use crate::context::Ctx;
use crate::formula::number;
use crate::guess;
use crate::words;

const PASSIVE: &str = super::mechanics::PASSIVE;

/// The key whose own use goes on to those beside its target.
pub(super) fn key_of(mechanic: &Mechanic) -> Option<Slot> {
    match mechanic {
        Mechanic::Spreads { on, every: 0 | 1, cooldown: None, .. } => match on.as_slice() {
            [Trigger::Hit(slot)] if *slot != Slot::P => Some(*slot),
            _ => None,
        },
        _ => None,
    }
}

/// How many of the enemies beside the target it gets to.
pub(super) fn others(over: Target) -> f64 {
    targets(over).map_or(0.0, |targets| targets - 1.0)
}

/// Whether the match has gone far enough for it.
fn reached(ctx: &Ctx, from: Option<&(String, u16)>) -> bool {
    from.is_none_or(|(name, at)| milestone::reached(ctx, name, *at))
}

/// Whether the same hits only come to the target with all of the stacks there.
fn at_full_stacks(kit: &Kit, dealt: &[Hit]) -> bool {
    kit.mechanics.iter().any(|mechanic| match mechanic {
        Mechanic::AtMaxStacks { hits, .. } => dealt.iter().any(|hit| hits.iter().any(|own| own.source == hit.source)),
        _ => false,
    })
}

/// Whether the key a hit comes from is there to deal it.
fn learned(ctx: &Ctx, hit: &Hit) -> bool {
    hit.ranks_of.is_none_or(|slot| slot == Slot::P || ctx.who.rank(slot) > 0)
}

/// What one of those beside the target takes: all of a blow, where the target of an attack only takes
/// what it adds to that attack.
fn beside(ctx: &Ctx, hit: &Hit, way: &hits::Way, share: f64) -> Packet {
    let whole = Hit { replaces_attack: false, ..hit.clone() };
    let delivery = hits::packet(ctx, hit, way, share).delivery;
    Packet { delivery, ..hits::packet(ctx, &whole, way, share) }
}

/// What a key does to those beside its target, in the key itself.
pub(super) fn put(ctx: &Ctx, key: &Key, mechanic: &Mechanic, way: &hits::Way, out: &mut combat::Ability) {
    let Mechanic::Spreads { over, from: count, hits: dealt, .. } = mechanic else { return };
    if !reached(ctx, count.as_ref()) {
        return;
    }
    let from = format!("{:?}", key.slot);
    let aim = Aim::Splash { targets: others(*over) };
    let each = hits::counting(ctx, &from, dealt, key.rank).into_iter().filter(|(hit, _)| learned(ctx, hit));
    let each = each.map(|(hit, share)| Packet { aim, ..beside(ctx, hit, way, share) });
    out.packets.extend(each.filter(|packet| matches!(packet.effect, PacketEffect::Damage(_))));
}

pub(super) fn effects(ctx: &Ctx, kit: &Kit, mechanic: &Mechanic, rank: u8) -> Vec<Effect> {
    match mechanic {
        Mechanic::Spreads { from, .. } if !reached(ctx, from.as_ref()) => Vec::new(),
        Mechanic::Spreads { on, every, cooldown, over, hits: dealt, controls, .. } => {
            // The key deals them itself.
            let dealt = if key_of(mechanic).is_some() { &[] } else { dealt.as_slice() };
            let wait = cooldown.as_ref().map_or(0.0, |wait| shortened(ctx, kit, number(ctx, wait, rank)));
            let when = if at_full_stacks(kit, dealt) { vec![Condition::StacksFull] } else { Vec::new() };
            spread(ctx, (on, *every, wait), others(*over), (dealt, controls), (when, rank))
        }
        Mechanic::OnLone { on, within, hits: dealt } => {
            let does = combat::Ability { packets: at_once(ctx, dealt, rank), range: guess::FAR, ..Default::default() };
            vec![Effect::Triggered {
                on: event(ctx, on),
                when: vec![Condition::TargetAlone(*within)],
                does: does.into(),
            }]
        }
        _ => Vec::new(),
    }
}

fn spread(
    ctx: &Ctx,
    (on, every, wait): (&[Trigger], u8, f64),
    targets: f64,
    (dealt, controls): (&[Hit], &[Control]),
    (when, rank): (Vec<Condition>, u8),
) -> Vec<Effect> {
    if every > 1 {
        let counted = words::counted(&ctx.who.casts, on);
        let hits = hits::strikes(ctx, dealt, rank, repeats::spaced(ctx, on, every, wait));
        return vec![Effect::NthBeside(NthBeside { counted, every, targets, hits })];
    }
    let mut does = combat::Ability {
        cooldown: wait,
        packets: at_once(ctx, dealt, rank),
        range: guess::FAR,
        shape: Shape::Beside { targets },
        on_hit: if dealt.iter().any(|hit| hit.on_hit) { 1.0 } else { 0.0 },
        ..Default::default()
    };
    control::held(ctx, PASSIVE, controls, rank).join(&mut does);
    if does.packets.is_empty() && does.controls.is_empty() && does.slows.is_empty() {
        return Vec::new();
    }
    let on: Event = event(ctx, on);
    vec![Effect::Triggered { on, when, does: does.into() }]
}

/// Hits set off by something that has landed already.
fn at_once(ctx: &Ctx, dealt: &[Hit], rank: u8) -> Vec<Packet> {
    let way = hits::Way { rank, ..Default::default() };
    let now = |hit: &Hit| match hit.timing {
        Timing::NextAttack | Timing::PerAttack | Timing::PerStack => Hit { timing: Timing::Instant, ..hit.clone() },
        _ => hit.clone(),
    };
    let each = hits::counting(ctx, PASSIVE, dealt, rank).into_iter().filter(|(hit, _)| learned(ctx, hit));
    each.map(|(hit, share)| beside(ctx, &now(hit), &way, share)).collect()
}

/// Whether what goes off around the champion gets to everyone, wherever they are.
pub(super) fn everywhere(sheet: &Ability) -> bool {
    sheet.target == Target::SelfCast && sheet.range.is_some_and(|range| range >= guess::FAR)
}
