//! Damage, heals and kit bonuses inside a piece, delivered the way the piece lends them.

use combat::{Ability, Aim, AllyPick, Delivery, Packet, PacketEffect};
use gamedata::gear::On;
use gamedata::kit::{Boost, Hit, HitKind, Timing, When};

use super::aims::How;
use crate::context::Ctx;
use crate::formula::{lower, number, scaled};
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
