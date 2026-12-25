//! Hits that carry what an attack carries: on-hit effects on others, and life steal.

use combat::{Ability, Aim, Counted, Effect, Event, Formula, PacketEffect, Scope, Stat, Term};
use gamedata::gear::{Effect as Does, Piece};
use gamedata::kit::HitKind;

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
    let through = |kind: HitKind| match kind {
        HitKind::Physical => combat::mitigation::multiplier(ordinary().armor),
        HitKind::Magic => combat::mitigation::multiplier(ordinary().magic_resist),
        _ => 1.0,
    };
    let dealt = |does: &Does| match does {
        Does::Hit(hit) => number(ctx, &hit.formula, 1) * hit.count * through(hit.kind),
        _ => 0.0,
    };
    let healing = share * piece.effects.iter().map(dealt).sum::<f64>();
    ctx.note(|| LeftOut::new(&piece.name, "its life steal, off an ordinary enemy", Why::Guessed, healing));
    let amount = ctx.stats().life_steal * healing / f64::from(every.max(1));
    if amount <= 0.0 {
        return Vec::new();
    }
    let heal = kit::packet(PacketEffect::Heal, Formula::flat(amount), Aim::Caster);
    let does = Box::new(Ability { packets: vec![heal], range: guess::FAR, ..Default::default() });
    vec![Effect::Triggered { on: Event::Counted(Counted::ATTACKS), when: Vec::new(), does }]
}
