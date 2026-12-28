//! What heals by the damage behind it: life steal on abilities, healing by their damage alone,
//! heals that last with a burn or with stacks, and damage taken that comes back.

use combat::{DamageType, Effect, GivesBack, Heals, Packet, PacketEffect, Rule, Term};
use gamedata::kit::{Ability, Hit, HitKind, Mechanic, Timing, Trigger};

use super::mechanics::of_what_was_dealt;
use crate::context::{ordinary, Ctx};
use crate::formula::{number, scaled};
use crate::guess;
use crate::words;

/// An ability that applies on-hit effects acts as an attack, life steal and all, unless its sheet
/// gives another share.
/// <https://wiki.leagueoflegends.com/en-us/Life_steal>
pub(super) fn life_steal(sheet: &Ability) -> f64 {
    let as_an_attack = |hit: &Hit| hit.on_hit && hit.kind == HitKind::Physical;
    let by_hits = if sheet.hits.iter().any(as_an_attack) { 1.0 } else { 0.0 };
    sheet.life_steal.unwrap_or(by_hits)
}

/// Where the sheet says a heal is a share of what was dealt, and writes it as what was asked of the
/// target, the resistances cut it as they cut the damage.
pub(super) fn after_resistances(sheet: &Ability, packets: &mut [Packet]) {
    if !sheet.heals_off_dealt {
        return;
    }
    let Some(kind) = sheet.hits.iter().find_map(|hit| words::damage(hit.kind)) else { return };
    let enemy = ordinary();
    let resist = match kind {
        DamageType::Physical => enemy.armor,
        DamageType::Magic => enemy.magic_resist,
        DamageType::True => 0.0,
    };
    let reads = |term: &Term| term.target || term.times.is_some_and(|(_, _, target)| target);
    for packet in packets.iter_mut().filter(|packet| packet.effect == PacketEffect::Heal) {
        if packet.amount.terms.iter().any(reads) {
            packet.amount = scaled(std::mem::take(&mut packet.amount), 100.0 / (100.0 + resist.max(0.0)));
        }
    }
}

/// The hit that takes the place of an attack is written without the plain one, which the attack
/// deals: a heal that is a share of the whole of it has that share too.
pub(super) fn replaced_attack(sheet: &Ability, packets: &mut [Packet]) {
    let replaces = |hit: &Hit| hit.replaces_attack && hit.timing == Timing::NextAttack;
    if !sheet.hits.iter().any(replaces) {
        return;
    }
    let armored = 100.0 / (100.0 + ordinary().armor.max(0.0));
    for packet in packets.iter_mut().filter(|packet| packet.effect == PacketEffect::Heal) {
        let dealt = packet.amount.terms.iter().filter(|term| term.stat == combat::Stat::DamageDealt);
        let share: f64 = dealt.map(|term| term.coef).sum();
        if share > 0.0 {
            packet.amount.terms.push(Term {
                coef: share * armored,
                stat: combat::Stat::AttackDamage,
                scope: combat::Scope::Total,
                target: false,
                times: None,
            });
        }
    }
}

/// Healing that only the abilities bring: no stat of the champion says it.
pub(super) fn abilities_only(on: &[Trigger]) -> bool {
    !on.is_empty() && on.iter().all(|trigger| matches!(trigger, Trigger::AbilityHit))
}

pub(super) fn of_abilities(ctx: &Ctx, share: &gamedata::kit::Formula, rank: u8) -> Effect {
    Effect::Rule(Rule::Heals(Heals::Abilities { share: number(ctx, share, rank) }))
}

/// A heal over time of a passive that also burns is there for as long as the burn is. `None` when
/// this is not one: `burn` is the damage of the sheet that takes its time.
pub(super) fn while_burning(
    ctx: &Ctx,
    sheet: &Ability,
    hit: &Hit,
    burn: (&Hit, combat::Counted),
    rank: u8,
) -> Option<Effect> {
    let (burns, applied) = burn;
    // A shield that takes its time is none of it.
    let (HitKind::Heal, Timing::Over(heals), Timing::Over(lasts)) = (hit.kind, &hit.timing, &burns.timing) else {
        return None;
    };
    let over = number(ctx, heals, rank).max(0.25);
    let each = scaled(super::hits::amount(ctx, hit, rank), 1.0 / over);
    let further = sheet.heal_further.unwrap_or(0.0);
    let seconds = number(ctx, lasts, rank);
    Some(Effect::Rule(Rule::Heals(Heals::Burning { applied, seconds, each, further })))
}

/// Stacks that heal their owner by a share of what they deal while held.
pub(super) fn of_stacks(held: &[Hit]) -> Option<Effect> {
    let drains = |hit: &&Hit| hit.kind == HitKind::Heal && of_what_was_dealt(&hit.formula);
    let share: f64 =
        held.iter().filter(drains).flat_map(|hit| &hit.formula.terms).filter_map(|term| term.coef.first()).sum();
    (share > 0.0).then_some(Effect::Rule(Rule::Heals(Heals::Stacks { share })))
}

/// Part of the damage taken while a key lasts, given back as health when it ends.
pub(super) fn gives_back(ctx: &Ctx, mechanic: &Mechanic, rank: u8) -> Option<GivesBack> {
    let Mechanic::GivesBack { seconds, first, first_seconds, share, most, missed, .. } = mechanic else {
        return None;
    };
    let most = most.as_ref().map_or(0.0, |most| number(ctx, most, rank));
    // All of it when the blow that ends it lands, which it does not always.
    let back = missed.as_ref().map_or(1.0, |missed| {
        let missed = number(ctx, missed, rank);
        guess::LAST_BLOW_LANDS + (1.0 - guess::LAST_BLOW_LANDS) * missed
    });
    let (first, share) = (number(ctx, first, rank), number(ctx, share, rank));
    Some(GivesBack { seconds: *seconds, first, first_seconds: *first_seconds, share, most, back })
}
