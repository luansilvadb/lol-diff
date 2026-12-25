//! What saves the owner at low health: shields, healing, stasis, delayed damage.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, Formula, HitKind, Scope, Stat, When};

use crate::calc::{add, scale, stat_formula};
use crate::make::*;

/// The shield's value, which each item names its own way.
fn shield_value(r: &Reader) -> Read<Formula> {
    // A named shield wins: some items keep unused figures under the plain melee and ranged names.
    let named = ["ShieldSize", "ShieldAmount", "ShieldValue"];
    if named.iter().any(|name| r.record.calc(name).is_some()) {
        return r.first_calc(&named).map(|(value, _)| value);
    }
    r.split_calc("MeleeItemCalcValue", "RangedItemCalcValue")
}

/// Protoplasm Harness: more health for a while, healed back over it, instead of a shield.
fn regrowth(r: &Reader) -> Read<Vec<Effect>> {
    let seconds = r.v("Duration")?;
    Ok(vec![
        grant(GearStat::Health, r.calc("MaxHealthGain")?, Some(seconds)),
        over(r.hit(HitKind::Heal, "TotalHealthRegen")?, seconds),
        boost(BoostStat::MoveSpeed, r.num("MSAmount")?, Some(seconds)),
        grant(GearStat::Tenacity, r.num("TenacityAmount")?, Some(seconds)),
    ])
}

pub fn lifeline(r: &Reader, out: &mut Out) -> Read<()> {
    let below = r.v(if r.has("LowHealthThreshold") { "LowHealthThreshold" } else { "HealthThreshold" })?;
    let mut effects = if r.has("MaxHealthGain") {
        regrowth(r)?
    } else {
        let value = hit(HitKind::Shield, shield_value(r)?, "ShieldValue");
        let lasts = r.v(if r.has("ShieldLifetime") { "ShieldLifetime" } else { "ShieldDuration" })?;
        let of = if r.text.contains("magic damage Shield") { DamageFilter::Magic } else { DamageFilter::All };
        let fades = r.text.contains("decaying");
        vec![if fades { decaying(value, of, lasts) } else { shield(value, of, Some(lasts)) }]
    };
    if r.has("BuffVamp") {
        effects.push(grant(GearStat::Omnivamp, r.num("BuffVamp")?, None));
    }
    let magic_only = r.text.contains("Taking magic damage");
    let piece = out.piece(r.name, Trigger::LowHealth { below }, On::Owner, effects);
    piece.cooldown(r.cooldown()?);
    if magic_only {
        piece.when(Condition::DamageIsMagic);
    }
    Ok(())
}

pub fn rebirth(r: &Reader, out: &mut Out) -> Read<()> {
    let health = scale(stat_formula(Stat::Health, Scope::Base, false), r.effect(1)?);
    let mana = scale(stat_formula(Stat::Mana, Scope::Total, false), r.effect(4)?);
    let back = Effect::Revive { health, mana: Some(mana), delay: r.effect(2)? };
    out.piece(r.name, Trigger::Lethal, On::Owner, vec![back]).cooldown(r.cooldown()?);
    Ok(())
}

pub fn ignore_pain(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.split_calc("MeleeItemCalcValue", "RangedItemCalcValue")?;
    let later = vec![Effect::Defer { share, seconds: r.v("BleedDurationWorst")? }];
    out.piece(r.name, Trigger::DamageTaken, On::Owner, later);
    out.review(format!("{}: true damage is not put off", r.name));
    Ok(())
}

pub fn defy(r: &Reader, out: &mut Out) -> Read<()> {
    let healed = over(r.hit(HitKind::Heal, "HealTotal")?, r.v("HealDuration")?);
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![Effect::ClearDeferred, healed]);
    Ok(())
}

pub fn ichorshield(r: &Reader, out: &mut Out) -> Read<()> {
    let kept = Effect::Overheal { cap: r.calc("OvershieldCalc")? };
    out.piece(r.name, Trigger::Always, On::Owner, vec![kept]);
    out.review(format!("{}: only life steal's excess feeds it, and it is often full as a fight starts", r.name));
    Ok(())
}

/// Fimbulwinter: a melee owner's shield on slowing or immobilizing, bigger against more enemies.
pub fn everlasting(r: &Reader, out: &mut Out) -> Read<()> {
    let mana = counted("CurrentMana", r.v("CurrentManaShieldRatio")?);
    let plain = add(r.calc("ShieldBase")?, mana);
    let crowded = scale(plain.clone(), 1.0 + r.v("Multiplier")?);
    let seconds = Some(r.v("ShieldDuration")?);
    let mut bigger = hit(HitKind::Shield, crowded, "Multiplier");
    bigger.when = When::AtBest;
    // Slowing only counts for a melee owner; immobilizing counts for both.
    let trigger = if r.ranged { Trigger::Immobilize } else { Trigger::Impair };
    let plain = hit(HitKind::Shield, plain, "ShieldBase");
    let effects = vec![shield(plain, DamageFilter::All, seconds), shield(bigger, DamageFilter::All, seconds)];
    out.piece(r.name, trigger, On::Owner, effects).cooldown(r.cooldown()?);
    out.review(format!("{}: with two or more champions near, the bigger shield is the one it gives", r.name));
    Ok(())
}
