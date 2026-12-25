//! One effect of a piece as part of what a triggered effect or a button does.

use combat::{Ability, Aim, AllyPick, BoostStat, Delivery, Formula, Packet, PacketEffect, Shape};
use gamedata::gear::{Amplify, DamageFilter, Effect as Does, GearStat, Grant, On, Refunded};
use gamedata::kit::{HitKind, Slot, StateKind, When};

use super::aims::How;
use super::amplify;
use super::lend::{boost, hit_on};
use crate::context::Ctx;
use crate::formula::{lower, number, scaled, share_of};
use crate::guess;
use crate::kit;
use crate::left_out::{LeftOut, Why};
use crate::words;

pub(super) fn carry(ctx: &Ctx, does: &Does, how: &How, out: &mut Ability) {
    let give = |out: &mut Ability, pick, effect, amount| give(ctx, how, out, pick, (effect, amount));
    let raise = |out: &mut Ability, stat, seconds, amount| {
        give(out, AllyPick::Strongest, PacketEffect::Boost { stat, seconds }, amount);
    };
    let whole = guess::WHOLE_FIGHT;
    let lent = how.seconds.unwrap_or(whole);
    match does {
        Does::Hit(hit) => hit_on(ctx, hit, hit.kind, how, out),
        Does::Adaptive(hit) => {
            let kind = if ctx.known().physical { HitKind::Physical } else { HitKind::Magic };
            hit_on(ctx, hit, kind, how, out);
        }
        Does::Shield { hit, of, seconds, .. } => {
            let share = if *of == DamageFilter::Physical { guess::PHYSICAL_SHIELD } else { 1.0 };
            let magic_only = hit.magic_only || *of == DamageFilter::Magic;
            let seconds = seconds.unwrap_or(guess::SHIELD_SECONDS);
            if hit.when == When::Always {
                let amount = scaled(lower(ctx, &hit.formula, 1), share * hit.count);
                give(out, AllyPick::Neediest, PacketEffect::Shield { seconds, magic_only }, amount);
            }
        }
        Does::Control(control) => {
            kit::held(ctx, how.name, std::slice::from_ref(control), 1).join(out);
            if how.on != On::Target {
                out.shape = Shape::Area { targets: guess::AREA_TARGETS };
            }
        }
        Does::Boost(raised) => boost(ctx, raised, how, lent, out),
        Does::Grant(given) => grant(ctx, given, how, lent, out),
        Does::Multiply(multiply) => match share_of(multiply.stat, multiply.scope, multiply.share) {
            Some((stat, amount)) => raise(out, stat, lent, amount),
            None => ctx.note(|| LeftOut::new(how.name, format!("{:?}", multiply.stat), Why::NoWord, multiply.share)),
        },
        Does::State(state) => match state.kind {
            StateKind::AttackReset => out.resets_attack = true,
            _ => out.packets.extend(kit::state(ctx, how.name, state, 1, None)),
        },
        Does::Dash(dash) => {
            let distance = dash.distance.unwrap_or(guess::DASH);
            // Whoever fights from afar blinks away; the rest, to reach someone.
            if dash.blink && ctx.who.ranged {
                out.packets.push(kit::packet(PacketEffect::Retreat, Formula::flat(distance), Aim::Caster));
            } else {
                out.dash = distance;
            }
        }
        Does::Amplify(more) | Does::Mark(more) => {
            let share = amplify::part(ctx, more.of);
            let amount = scaled(lower(ctx, &more.amount, 1), share);
            let effect = PacketEffect::Boost { stat: BoostStat::Damage, seconds: more.seconds.unwrap_or(lent) };
            out.packets.push(kit::packet(effect, amount, Aim::Caster));
        }
        Does::Expose(Amplify { amount, of, seconds, .. }) => {
            let amount = scaled(lower(ctx, amount, 1), amplify::part(ctx, *of));
            raise(out, BoostStat::DamageReduction, seconds.unwrap_or(lent), amount);
        }
        Does::Weaken { amount, seconds } => {
            raise(out, BoostStat::Damage, seconds.unwrap_or(lent), lower(ctx, amount, 1));
        }
        Does::Mitigate(less) => {
            let amount = lower(ctx, &less.amount, 1);
            let seconds = less.seconds.unwrap_or(lent);
            if less.flat {
                // Points off the next few hits are a shield of that size.
                let hits = f64::from(less.hits.unwrap_or(1));
                let shield = PacketEffect::Shield { seconds, magic_only: false };
                give(out, AllyPick::Neediest, shield, scaled(amount, hits));
            } else {
                let share = amplify::part_taken(less.of);
                give(
                    out,
                    AllyPick::Neediest,
                    PacketEffect::Boost { stat: BoostStat::DamageReduction, seconds },
                    scaled(amount, share),
                );
            }
        }
        Does::Shred(shred) => {
            for aim in how.aims(ctx, AllyPick::Strongest) {
                out.packets.extend(kit::shred(ctx, shred, 1, aim));
            }
        }
        Does::Grievous { seconds, .. } => {
            give(out, AllyPick::Weakest, PacketEffect::Wound { seconds: *seconds }, Formula::default())
        }
        Does::Cleanse { airborne, .. } => {
            give(out, AllyPick::Neediest, PacketEffect::Cleanse { airborne: *airborne }, Formula::default());
        }
        Does::Refund(refund) if refund.what != Refunded::Itself => {
            out.packets.extend(kit::give_back(ctx, refund, 1, 0))
        }
        Does::RefundTotal { share, .. } => {
            let casts = &ctx.who.casts;
            let effect = PacketEffect::Refund { abilities: casts.of(Slot::R), share: false };
            let seconds = scaled(lower(ctx, share, 1), casts.ultimate_cooldown);
            out.packets.push(kit::packet(effect, seconds, Aim::Caster));
        }
        Does::Restore { mana } => give(out, AllyPick::Neediest, PacketEffect::Mana, lower(ctx, mana, 1)),
        Does::ShieldBreak { amount, seconds } => {
            give(out, AllyPick::Weakest, PacketEffect::ShieldBreak { seconds: *seconds }, lower(ctx, amount, 1));
        }
        Does::Crit { share, true_bonus, attacks } => out.packets.push(Packet {
            effect: PacketEffect::Crit { true_bonus: *true_bonus },
            amount: Formula::flat(*share),
            delivery: Delivery::NextAttacks { attacks: f64::from(*attacks) },
            aim: Aim::Enemy,
            crit: false,
        }),
        Does::ClearDeferred => {
            out.packets.push(kit::packet(PacketEffect::ClearDeferred, Formula::default(), Aim::Caster))
        }
        Does::ResetAttack => out.resets_attack = true,
        Does::Lasting { seconds, effects } => {
            let lent = How { seconds: Some(*seconds), ..how.clone() };
            effects.iter().for_each(|effect| carry(ctx, effect, &lent, out));
        }
        Does::ForAttacks { attacks, seconds, effects } => {
            // As long as those attacks take, at the fighter's own pace.
            let takes = f64::from(*attacks) / ctx.stats().attack_speed.max(0.2);
            let seconds = seconds.map_or(takes, |most| most.min(takes));
            let lent = How { seconds: Some(seconds), attacks: Some(f64::from(*attacks)), ..how.clone() };
            effects.iter().for_each(|effect| carry(ctx, effect, &lent, out));
        }
        Does::Delayed { seconds, effects } => {
            let first = out.packets.len();
            effects.iter().for_each(|effect| carry(ctx, effect, how, out));
            for packet in &mut out.packets[first..] {
                packet.delivery = Delivery::OverTime { seconds: *seconds };
            }
        }
        // What fills a count is read where the count is; energy and charges, where they are spent.
        Does::Gauge { .. } | Does::Store { .. } | Does::Empty { .. } | Does::Charge { .. } | Does::Refund(_) => {}
        other => {
            let debug = format!("{other:?}");
            let name = debug.split([' ', '{', '(']).next().unwrap_or_default().to_string();
            ctx.note(|| LeftOut::new(how.name, name, Why::NoWord, 0.0));
        }
    }
}

/// `effect` on everyone the piece lands on.
fn give(ctx: &Ctx, how: &How, out: &mut Ability, pick: AllyPick, (effect, amount): (PacketEffect, Formula)) {
    for aim in how.aims(ctx, pick) {
        out.packets.push(Packet { effect, amount: amount.clone(), delivery: Delivery::Instant, aim, crit: false });
    }
}

/// A stat for a while.
fn grant(ctx: &Ctx, given: &Grant, how: &How, lent: f64, out: &mut Ability) {
    let seconds = given.seconds.unwrap_or(lent);
    let mut amount = lower(ctx, &given.amount, 1);
    if let Some(cap) = &given.cap {
        amount.ceiling = Some(number(ctx, cap, 1));
    }
    let rate = |out: &mut Ability, effect| {
        give(ctx, how, out, AllyPick::Neediest, (effect, scaled(amount.clone(), seconds)));
    };
    // Only an adaptive bonus has to know which way it goes.
    let physical = given.stat == GearStat::AdaptiveForce && ctx.known().physical;
    match (given.stat, words::grant(given.stat, physical)) {
        (GearStat::HealthPerSecond, _) => rate(out, PacketEffect::Heal),
        (GearStat::ManaPerSecond, _) => rate(out, PacketEffect::Mana),
        (_, Some((stat, unit))) => {
            let effect = PacketEffect::Boost { stat, seconds };
            give(ctx, how, out, AllyPick::Strongest, (effect, scaled(amount, unit)));
        }
        (stat, None) => {
            let size = number(ctx, &given.amount, 1);
            ctx.note(|| LeftOut::new(how.name, format!("{stat:?}"), Why::NoWord, size));
        }
    }
}
