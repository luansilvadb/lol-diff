//! Stats and states an ability gives for a while.

use combat::{Aim, AllyPick, BoostStat as Fight, Delivery, Packet, PacketEffect, Resist, StateKind as To};
use gamedata::gear::Shred;
use gamedata::kit::{Boost, BoostStat, Formula, State, StateKind};

use crate::context::Ctx;
use crate::formula::{lower, number, scaled};
use crate::guess;
use crate::left_out::{LeftOut, Why};
use crate::words;

pub(crate) fn packet(effect: PacketEffect, amount: combat::Formula, aim: Aim) -> Packet {
    Packet { effect, amount, delivery: Delivery::Instant, aim, crit: false }
}

/// The stat a boost raises in a fight, and the share of its amount that does.
fn stat(ctx: &Ctx, from: &str, boost: &Boost, rank: u8) -> Option<(Fight, f64)> {
    if let Some(stat) = words::boost(boost.stat) {
        return Some((stat, 1.0));
    }
    let name = format!("{:?}", boost.stat);
    let size = || number(ctx, &boost.amount, rank);
    match boost.stat {
        // One kind of damage is about half of what a fighter takes.
        BoostStat::MagicReduction | BoostStat::PhysicalReduction => {
            ctx.note(|| LeftOut::new(from, name, Why::Guessed, size()));
            Some((Fight::DamageReduction, 0.5))
        }
        _ => {
            ctx.note(|| LeftOut::new(from, name, Why::NoWord, size()));
            None
        }
    }
}

/// `boost` for `seconds`, on the champion.
pub(crate) fn own(ctx: &Ctx, from: &str, boost: &Boost, rank: u8, seconds: f64) -> Option<Packet> {
    let (stat, share) = stat(ctx, from, boost, rank)?;
    let amount = scaled(lower(ctx, &boost.amount, rank), share);
    Some(packet(PacketEffect::Boost { stat, seconds }, amount, Aim::Caster))
}

/// The same, on an ally when it is an ally's.
pub(crate) fn timed(ctx: &Ctx, from: &str, boost: &Boost, rank: u8, seconds: f64) -> Option<Packet> {
    if boost.ally && ctx.who.alone {
        ctx.note(|| LeftOut::new(from, format!("{:?}", boost.stat), Why::NoAlly, 0.0));
        return None;
    }
    let aim = if boost.ally { Aim::Ally(AllyPick::Strongest) } else { Aim::Caster };
    Some(Packet { aim, ..own(ctx, from, boost, rank, seconds)? })
}

/// `boost` taken away from the enemy: the simulator takes what is aimed at one, so the amounts
/// that say how much goes, which are negative, turn around.
pub(crate) fn taken(ctx: &Ctx, from: &str, boost: &Boost, rank: u8, seconds: f64) -> Option<Packet> {
    let (stat, share) = stat(ctx, from, boost, rank)?;
    let amount = scaled(lower(ctx, &boost.amount, rank), -share);
    Some(packet(PacketEffect::Boost { stat, seconds }, amount, Aim::Enemy))
}

/// How long a boost lasts, `otherwise` when it does not say.
pub(crate) fn seconds(ctx: &Ctx, given: Option<&Formula>, rank: u8, otherwise: f64) -> f64 {
    given.map(|given| number(ctx, given, rank)).filter(|seconds| *seconds > 0.0).unwrap_or(otherwise)
}

/// A state of the champion. `None` for what is not a state there: see [`resets`].
pub(crate) fn state(ctx: &Ctx, from: &str, state: &State, rank: u8, lasts: Option<f64>) -> Option<Packet> {
    let kind = match state.kind {
        StateKind::Untargetable => To::Untargetable,
        StateKind::Invulnerable => To::Invulnerable,
        StateKind::Invisible => To::Invisible,
        StateKind::CcImmune => To::CcImmune,
        StateKind::SpellShield => To::SpellShield,
        StateKind::Stasis => To::Stasis,
        StateKind::Undying => To::Undying,
        StateKind::Dodge | StateKind::Block => To::Evasive,
        StateKind::AttackReset => return None,
        StateKind::SlowImmune => {
            let seconds = seconds(ctx, state.seconds.as_ref(), rank, lasts.unwrap_or(guess::LASTING_SECONDS));
            let whole = combat::Formula::flat(1.0);
            return Some(packet(PacketEffect::Boost { stat: Fight::SlowResist, seconds }, whole, Aim::Caster));
        }
    };
    if state.seconds.is_none() {
        let named = format!("{:?}", state.kind);
        // Going unseen with no time is what a champion does between fights.
        let why = if kind == To::Invisible { Why::OutsideFights } else { Why::Guessed };
        ctx.note(|| LeftOut::new(from, named, why, 0.0));
        if kind == To::Invisible {
            return None;
        }
    }
    let seconds = seconds(ctx, state.seconds.as_ref(), rank, guess::STATE_SECONDS);
    Some(packet(PacketEffect::State { kind, seconds }, combat::Formula::default(), Aim::Caster))
}

pub(crate) fn resets(states: &[State]) -> bool {
    states.iter().any(|state| state.kind == StateKind::AttackReset)
}

/// Resistances the target loses.
pub(crate) fn shred(ctx: &Ctx, shred: &Shred, rank: u8, aim: Aim) -> Vec<Packet> {
    let both = [(Resist::Armor, &shred.armor), (Resist::MagicResist, &shred.magic_resist)];
    let seconds = shred.seconds;
    both.into_iter()
        .filter_map(|(stat, amount)| {
            let effect = if shred.percent {
                PacketEffect::Reduction { stat, seconds }
            } else {
                PacketEffect::Strip { stat, seconds }
            };
            Some(packet(effect, lower(ctx, amount.as_ref()?, rank), aim))
        })
        .collect()
}
