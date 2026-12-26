//! The simulator's word for what sets a piece off.

use combat::{Against, Counted, Event, Hitters};
use gamedata::gear::{Condition as When, Piece, Trigger};
use gamedata::kit::Slot;

use crate::context::Ctx;
use crate::guess;

/// The simulator's event for the trigger; `None` when no fight between champions has it.
pub(super) fn event(ctx: &Ctx, piece: &Piece) -> Option<Event> {
    let casts = &ctx.who.casts;
    let any = Counted { attacks: true, abilities: casts.damaging };
    let abilities = |mask: u16| Event::Counted(Counted { attacks: false, abilities: mask });
    // The first attack out of hiding is the first one of the fight.
    if piece.conditions.iter().any(|when| matches!(when, When::Unseen(_))) {
        return Some(Event::Start);
    }
    Some(match piece.trigger {
        Trigger::Attack | Trigger::AttackAfterCast { .. } | Trigger::CriticalStrike => Event::Counted(Counted::ATTACKS),
        Trigger::Hit | Trigger::Damage => Event::Counted(any),
        Trigger::NthAttack { every } => nth(Counted::ATTACKS, every, 0.0),
        Trigger::NthHit { hits, window } => nth(any, hits, window.unwrap_or(0.0)),
        Trigger::Energized | Trigger::EnergizedOrAbility => {
            let per_attack = guess::ENERGY_PER_ATTACK + ctx.known().energy;
            Event::Energized { per_attack, per_second: guess::ENERGY_PER_SECOND }
        }
        Trigger::HealthDealt { share, window } => Event::HealthDealt { share, within: window },
        Trigger::AbilityHit if piece.conditions.contains(&When::DamageIsMagic) => abilities(casts.magic),
        Trigger::AbilityHit => abilities(casts.damaging),
        Trigger::UltimateHit => abilities(casts.damaging & casts.of(Slot::R)),
        Trigger::Cast => Event::Cast(casts.own()),
        Trigger::UltimateCast => Event::Cast(casts.of(Slot::R)),
        Trigger::SummonerCast => Event::Cast(spells(ctx, piece)),
        Trigger::PhysicalDamage => Event::Counted(Counted { attacks: true, abilities: casts.physical }),
        Trigger::MagicDamage => abilities(casts.magic),
        Trigger::DamageTaken => hurt(ctx, piece),
        Trigger::PhysicalDamageTaken => Event::Hurt(Against::Physical),
        Trigger::MagicDamageTaken => Event::Hurt(Against::Magic),
        Trigger::AttackTaken => Event::Hurt(Against::Attacks),
        Trigger::Impair => Event::Impair,
        Trigger::Immobilize => Event::Immobilize,
        Trigger::Controlled | Trigger::Immobilized => Event::Controlled,
        Trigger::Support => Event::Support,
        Trigger::Shielded => Event::Shielded,
        Trigger::Takedown | Trigger::Kill => Event::Takedown,
        Trigger::Every { .. } | Trigger::DamageDealtOrTaken | Trigger::Always => Event::Every,
        Trigger::AllyDamage if ctx.who.alone => return None,
        Trigger::AllyDamage => Event::Every,
        Trigger::LowHealth { below } => Event::HealthBelow(below),
        Trigger::Lethal => Event::HealthBelow(LETHAL_BELOW),
        Trigger::Active | Trigger::OpeningAttack => Event::Start,
        Trigger::OutOfCombat { .. } => Event::Start,
        Trigger::UnitKill => return None,
    })
}

/// Every so many hits on the same champion.
fn nth(counted: Counted, every: u8, within: f64) -> Event {
    Event::Nth { counted, by: Hitters::Holder, every, within, rest: 0.0 }
}

/// Any damage, or the piece says how much of it.
fn hurt(ctx: &Ctx, piece: &Piece) -> Event {
    let enough = piece.conditions.iter().find_map(|condition| match condition {
        When::DamageWithin { first, last, window } => {
            let grown = (f64::from(ctx.who.level) - 1.0) / (LAST_LEVEL - 1.0);
            Some(Event::HurtBy { damage: first + (last - first) * grown.clamp(0.0, 1.0), within: *window })
        }
        _ => None,
    });
    enough.unwrap_or(Event::Hurt(Against::All))
}

/// The level at which what grows with it stops there.
const LAST_LEVEL: f64 = 18.0;

/// Health share at which the next blow is taken to be the last.
const LETHAL_BELOW: f64 = 0.15;

fn spells(ctx: &Ctx, piece: &Piece) -> u16 {
    let least = piece.conditions.iter().find_map(|condition| match condition {
        When::SummonerCooldownAtLeast(seconds) => Some(*seconds),
        _ => None,
    });
    let long = |cooldown: f64| cooldown >= least.unwrap_or(0.0);
    ctx.who.casts.spells.iter().filter(|(_, cooldown)| long(*cooldown)).fold(0, |mask, (spell, _)| mask | spell)
}

/// The owner has no ability that sets it off.
pub(super) fn never(on: Event) -> bool {
    match on {
        Event::Cast(abilities) => abilities == 0,
        Event::Counted(counted) => !counted.attacks && counted.abilities == 0,
        _ => false,
    }
}

/// It goes off on helping an ally.
pub(super) fn helps(piece: &Piece) -> bool {
    piece.trigger == Trigger::Support
}
