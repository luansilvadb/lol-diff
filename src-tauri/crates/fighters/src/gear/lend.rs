//! Damage, heals, kit bonuses and stats inside a piece, delivered the way the piece lends them.

use combat::{Ability, Aim, AllyPick, Delivery, Packet, PacketEffect};
use gamedata::gear::{DamageFilter, GearStat, Grant, On};
use gamedata::kit::{Boost, Hit, HitKind, Timing, When};

use super::aims::How;
use super::carry::give;
use crate::context::Ctx;
use crate::formula::{lower, number, scaled};
use crate::guess;
use crate::kit;
use crate::left_out::{LeftOut, Why};
use crate::words;

pub(super) fn boost(ctx: &Ctx, raised: &Boost, how: &How, lent: f64, out: &mut Ability) {
    let Some(stat) = words::boost(raised.stat) else {
        ctx.note(|| LeftOut::new(how.name, format!("{:?}", raised.stat), Why::NoWord, 0.0));
        return;
    };
    let seconds = raised.duration.as_ref().map_or(lent, |given| number(ctx, given, 1));
    // What is aimed at an enemy is taken away, so an amount that says "less" turns around.
    let sign = if how.harms() { -1.0 } else { 1.0 };
    let amount = scaled(lower(ctx, &raised.amount, 1), sign);
    for aim in how.aims(ctx, AllyPick::Strongest) {
        out.packets.push(kit::packet(PacketEffect::Boost { stat, seconds }, amount.clone(), aim));
    }
}

pub(super) fn hit_on(ctx: &Ctx, hit: &Hit, kind: HitKind, how: &How, out: &mut Ability) {
    if hit.when != When::Always {
        return;
    }
    let (effect, _) = kit::lands(&Hit { kind, ..hit.clone() }, false);
    let mut amount = scaled(lower(ctx, &hit.formula, 1), hit.count);
    let delivery = match &hit.timing {
        Timing::Instant | Timing::PerStack => match how.attacks {
            Some(attacks) if how.harms() => Delivery::NextAttacks { attacks },
            _ => Delivery::Instant,
        },
        Timing::NextAttack => Delivery::NextAttacks { attacks: 1.0 },
        Timing::PerAttack => match (how.attacks, how.seconds) {
            (Some(attacks), _) => Delivery::NextAttacks { attacks },
            (None, Some(seconds)) => Delivery::OnAttacks { seconds },
            (None, None) => Delivery::Instant,
        },
        Timing::Over(seconds) => Delivery::OverTime { seconds: number(ctx, seconds, 1) },
        Timing::Every { interval, seconds } => {
            let seconds = seconds.as_ref().map_or(1.0, |seconds| number(ctx, seconds, 1));
            amount = scaled(amount, kit::ticks(seconds, *interval));
            Delivery::OverTime { seconds }
        }
    };
    let crit = kit::crits(hit);
    // An effect lent to whoever is helped goes on their own attacks, which only the owner's can.
    let lent_attack = matches!(delivery, Delivery::OnAttacks { .. } | Delivery::NextAttacks { .. });
    if lent_attack && matches!(effect, PacketEffect::Damage(_)) && !how.harms() {
        if how.on != On::Ally {
            out.packets.push(Packet { effect, amount, delivery, aim: Aim::Enemy, crit });
        }
        return;
    }
    // What heals around the owner heals the owner, off those it hurt.
    let own = how.harms() && !matches!(effect, PacketEffect::Damage(_));
    let aims = if own { vec![Aim::Caster] } else { how.aims(ctx, AllyPick::Neediest) };
    for aim in aims {
        out.packets.push(Packet { effect, amount: amount.clone(), delivery, aim, crit });
    }
}

/// A shield for `seconds` against one kind of damage, or against all of it.
pub(super) fn shield_on(ctx: &Ctx, hit: &Hit, of: DamageFilter, seconds: f64, how: &How, out: &mut Ability) {
    if hit.when != When::Always {
        return;
    }
    let share = if of == DamageFilter::Physical { guess::PHYSICAL_SHIELD } else { 1.0 };
    let magic_only = hit.magic_only || of == DamageFilter::Magic;
    let amount = scaled(lower(ctx, &hit.formula, 1), share * hit.count);
    give(ctx, how, out, AllyPick::StrongestInDanger, (PacketEffect::Shield { seconds, magic_only }, amount));
}

/// A stat for a while.
pub(super) fn grant(ctx: &Ctx, given: &Grant, how: &How, lent: f64, out: &mut Ability) {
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
        (GearStat::ManaPerSecond, _) if ctx.who.uses_mana => rate(out, PacketEffect::Mana),
        (GearStat::ManaPerSecond, _) => {}
        // What the abilities will cost on top is paid when it is pressed.
        (GearStat::ManaCostPercent, _) => {
            let cost = number(ctx, &given.amount, 1) * ctx.who.casts.mana_per_second * seconds;
            out.mana_cost += cost;
            ctx.note(|| LeftOut::new(how.name, "the mana its casts cost more, paid at once", Why::Guessed, cost));
        }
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
