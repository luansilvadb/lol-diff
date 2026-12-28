//! Stats and states an ability gives for a while.

use combat::{Aim, AllyPick, BoostStat as Fight, Delivery, Packet, PacketEffect, Resist, StateKind as To};
use gamedata::gear::Shred;
use gamedata::kit::{Boost, BoostStat, Formula, Kit, Slot, State, StateKind};

use super::hits::Way;
use super::keys::Key;
use super::{cooldown, for_good, whom};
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
    if boost.stat == BoostStat::FlatReduction {
        let effect = PacketEffect::Guard { hits: guess::ALL_HITS, seconds, at_most: guess::MOST_OF_A_HIT };
        return Some(packet(effect, lower(ctx, &boost.amount, rank), Aim::Caster));
    }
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

/// What a key takes from whom it hits, for `seconds`. Brought `with` another key, it is there only in
/// the part of a fight that one's own bonus is.
pub(super) fn weakened(
    ctx: &Ctx,
    kit: &Kit,
    from: &str,
    (boosts, with): (&[Boost], Option<Slot>),
    rank: u8,
    seconds: f64,
) -> Vec<Packet> {
    let up = with.map_or(1.0, |by| {
        let learned = ctx.who.rank(by);
        let mut raised = kit.abilities.iter().filter(|a| a.slot == by).flat_map(|a| &a.boosts);
        let given = raised.find_map(|boost| boost.duration.as_ref());
        cooldown::uptime(kit, learned, by, self::seconds(ctx, given, learned.max(1), guess::LASTING_SECONDS))
    });
    let cut = boosts.iter().filter(|_| up > 0.0).filter_map(|boost| taken(ctx, from, boost, rank, seconds));
    cut.map(|packet| Packet { amount: scaled(packet.amount, up), ..packet }).collect()
}

/// What the sheet of a key raises for a while and the states it gives, each with whom it is for.
pub(super) fn gifts(ctx: &Ctx, from: &str, key: &Key, way: &Way) -> Vec<whom::Gift> {
    let (sheet, rank) = (key.sheet, key.rank);
    let mut out = Vec::new();
    let lasts = way.seconds.unwrap_or(guess::LASTING_SECONDS);
    for raised in sheet.boosts.iter().filter(|raised| !for_good::stays(sheet, raised)) {
        if raised.conditional {
            ctx.note(|| LeftOut::new(from, format!("{:?}", raised.stat), Why::Conditional, 0.0));
            continue;
        }
        if raised.duration.is_none() && way.seconds.is_none() {
            ctx.note(|| LeftOut::new(from, format!("how long {:?} lasts", raised.stat), Why::Guessed, lasts));
        }
        let packet = own(ctx, from, raised, rank, seconds(ctx, raised.duration.as_ref(), rank, lasts));
        out.extend(packet.map(|packet| (whom::named(sheet, &raised.stat), packet)));
    }
    for given in &sheet.states {
        let packet = state(ctx, from, given, rank, way.seconds);
        out.extend(packet.map(|packet| (whom::named(sheet, &given.kind), packet)));
    }
    out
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
        StateKind::Dodge => To::Evasive,
        StateKind::Block => To::Walled,
        StateKind::Shrouded => To::Shrouded,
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
    let whole = seconds(ctx, state.seconds.as_ref(), rank, guess::STATE_SECONDS);
    let seconds = if kind == To::Walled { guess::behind_a_wall(whole) } else { whole };
    let within = combat::Formula::flat(state.within.unwrap_or(0.0));
    Some(packet(PacketEffect::State { kind, seconds }, within, Aim::Caster))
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
