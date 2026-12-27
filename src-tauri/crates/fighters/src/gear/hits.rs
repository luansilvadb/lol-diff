//! Hits that carry what an attack carries: on-hit effects on others, and life steal.

use combat::{Ability, Aim, Counted, Effect, Event, Formula, PacketEffect, Scope, Stat, Term};
use gamedata::gear::{Effect as Does, Piece, Trigger};
use gamedata::kit::{Factor, Hit, HitKind, Stat as Of};

use super::aims::How;
use crate::context::{ordinary, Ctx};
use crate::formula::number;
use crate::guess;
use crate::kit;
use crate::left_out::{LeftOut, Why};

/// The attack's on-hit effects, the champion's own among them, on those standing beside its
/// target. The simulator only puts them on whom the piece lands: on the same enemies, as many
/// times as there are others to hit.
pub(super) fn beside(ctx: &Ctx, share: f64, how: &How, out: &mut Ability) {
    if ctx.who.alone {
        return;
    }
    let others = how.splashed.min(guess::SPLASHED);
    out.on_hit += share * others;
    let what = "on-hit effects of those beside land on the attack's own target";
    ctx.note(|| LeftOut::new(how.name, what, Why::Guessed, share * others));
    uncounted(ctx, how.name, share * others);
}

/// The simulator repeats the damage of on-hit effects, not the count of hits some of them keep.
pub(super) fn uncounted(ctx: &Ctx, name: &str, hits: f64) {
    let what = "hits it adds do not count for marks and stacks of hits, for each attack that sets it off";
    ctx.note(|| LeftOut::new(name, what, Why::NoWord, hits));
}

/// Life steal off the damage the same use has dealt.
pub(super) fn drains(share: f64, out: &mut Ability) {
    let steal = Some((Stat::LifeSteal, Scope::Total, false));
    let dealt = Term { coef: share, stat: Stat::DamageDealt, scope: Scope::Total, target: false, times: steal };
    let amount = Formula { terms: vec![dealt], ..Default::default() };
    out.packets.push(kit::packet(PacketEffect::Heal, amount, Aim::Caster));
}

/// The same for damage that comes every so many attacks, which there heals nobody: spread over
/// them, after the resistances of an ordinary enemy.
pub(super) fn drains_every(ctx: &Ctx, piece: &Piece, every: u8, share: f64) -> Vec<Effect> {
    let healing = share * landed(ctx, piece);
    ctx.note(|| LeftOut::new(&piece.name, "its life steal, off an ordinary enemy", Why::Guessed, healing));
    each_attack(ctx.stats().life_steal * healing, every)
}

/// The share of the damage just dealt that `heal` gives back, zero for one that is an amount.
fn of_dealt(ctx: &Ctx, heal: &Hit) -> f64 {
    let with = |dealt: f64| {
        let read = |factor: &Factor| match factor {
            Factor::Stat(of) if of.stat == Of::DamageDealt => dealt,
            _ => 0.0,
        };
        heal.formula.value(1, ctx.who.level, &read)
    };
    with(1.0) - with(0.0)
}

/// The share of an ally's damage a piece heals by: what an ally's damage sets off gives back a part
/// of that damage, not of the piece's own, which hits nobody. `None` for any other piece.
pub(super) fn of_ally(ctx: &Ctx, piece: &Piece) -> Option<f64> {
    if piece.trigger != Trigger::AllyDamage {
        return None;
    }
    let share = |does: &Does| match does {
        Does::Hit(heal) if heal.kind == HitKind::Heal => of_dealt(ctx, heal),
        _ => 0.0,
    };
    let share: f64 = piece.effects.iter().map(share).sum();
    (share > 0.0).then_some(share)
}

/// Healing for a share of what the same piece deals every so many attacks, spread the same way:
/// that damage and what hangs on it are not one use there. `None` for any other hit.
pub(super) fn heals_every(ctx: &Ctx, piece: &Piece, every: u8, heal: &Hit) -> Option<Vec<Effect>> {
    let share = of_dealt(ctx, heal);
    if share <= 0.0 {
        return None;
    }
    let healing = share * landed(ctx, piece);
    ctx.note(|| LeftOut::new(&piece.name, "its healing, off an ordinary enemy", Why::Guessed, healing));
    Some(each_attack(healing, every))
}

/// The share of damage of a kind that gets past the resistances of an ordinary enemy.
pub(super) fn through(kind: HitKind) -> f64 {
    match kind {
        HitKind::Physical => combat::mitigation::multiplier(ordinary().armor),
        HitKind::Magic => combat::mitigation::multiplier(ordinary().magic_resist),
        _ => 1.0,
    }
}

/// What the damage of a piece comes to past the resistances of an ordinary enemy.
fn landed(ctx: &Ctx, piece: &Piece) -> f64 {
    let dealt = |does: &Does| match does {
        Does::Hit(hit) => number(ctx, &hit.formula, 1) * hit.count * through(hit.kind),
        _ => 0.0,
    };
    piece.effects.iter().map(dealt).sum()
}

/// Healing that comes every so many attacks, a part of it with each.
fn each_attack(healing: f64, every: u8) -> Vec<Effect> {
    let amount = healing / f64::from(every.max(1));
    if amount <= 0.0 {
        return Vec::new();
    }
    let heal = kit::packet(PacketEffect::Heal, Formula::flat(amount), Aim::Caster);
    let does = Box::new(Ability { packets: vec![heal], range: guess::FAR, ..Default::default() });
    vec![Effect::Triggered { on: Event::Counted(Counted::ATTACKS), when: Vec::new(), does }]
}
