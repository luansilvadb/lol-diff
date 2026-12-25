//! Potions, elixirs, wards and trinkets.

use gamedata::gear::{Condition, GearStat, On, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Charges, HitKind};

use crate::calc::constant;
use crate::make::*;

/// The potions' "Consume" or "Active": health over time. Elixirs have no data values, only effects.
pub fn potion(r: &Reader, out: &mut Out) -> Read<()> {
    let heal = hit(HitKind::Heal, r.num("HealAmount")?, "HealAmount");
    let seconds = r.v("PotionDuration")?;
    let piece = out.piece(r.name, Trigger::Active, On::Owner, vec![over(heal, seconds)]);
    piece.active();
    if let Some(max) = r.opt("MaxCharges") {
        piece.charges = Some(Charges { max: max.round() as u8, recharge: Vec::new() });
    }
    out.utility(UtilityKind::LaneSustain, r.name, Some(r.num("HealAmount")?));
    Ok(())
}

// Elixirs are only sold from this level on.
fn buy_level(r: &Reader) -> Read<Condition> {
    Ok(Condition::MinLevel(r.v("RequiredLevel")?.round() as u8))
}

fn minutes(r: &Reader, index: usize) -> Read<f64> {
    Ok(r.effect(index)? * 60.0)
}

pub fn elixir_of_iron(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = Some(minutes(r, 3)?);
    let effects = vec![
        grant(GearStat::Health, constant(r.effect(1)?), seconds),
        grant(GearStat::Tenacity, constant(r.effect(2)?), seconds),
    ];
    let level = buy_level(r)?;
    out.piece(r.name, Trigger::Active, On::Owner, effects).active().when(level);
    // The trail lasts as long as the elixir.
    let trail = ally_boost(BoostStat::MoveSpeed, constant(r.effect(4)?), seconds);
    out.piece(r.name, Trigger::Active, On::Allies, vec![trail]).active();
    Ok(())
}

pub fn elixir_of_sorcery(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = minutes(r, 4)?;
    let effects = vec![
        grant(GearStat::AbilityPower, constant(r.effect(2)?), Some(seconds)),
        grant(GearStat::BaseManaRegenPercent, constant(r.effect(6)? * 0.05), Some(seconds)),
    ];
    let level = buy_level(r)?;
    out.piece(r.name, Trigger::Active, On::Owner, effects).active().when(level);
    let extra = hit(HitKind::True, constant(r.effect(3)?), "Effect3Amount");
    let cooldown = constant(r.effect(5)?);
    out.piece(r.name, Trigger::Damage, On::Target, vec![damage(extra)]).cooldown_each(cooldown);
    Ok(())
}

pub fn elixir_of_wrath(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = Some(minutes(r, 4)?);
    let effects = vec![
        grant(GearStat::AttackDamage, constant(r.effect(2)?), seconds),
        grant(GearStat::PhysicalVamp, constant(r.effect(3)?), seconds),
    ];
    let level = buy_level(r)?;
    out.piece(r.name, Trigger::Active, On::Owner, effects).active().when(level);
    Ok(())
}

pub fn ward(r: &Reader, out: &mut Out) -> Read<()> {
    // The trinkets keep how long a ward or a reveal lasts in their unnamed effect amounts.
    out.utility(UtilityKind::Vision, r.name, None);
    for index in 1..=15 {
        r.effect(index).ok();
    }
    for name in [
        "MaxWardsPlaced",
        "GameTimeThreshold",
        "MaxAmmo",
        "StartingSingleChargeTime",
        "EndingSingleChargeTime",
        "Duration",
        "MaxAmmoPre",
        "StartingRadius",
        "EndingRadius",
        "RequiredLevel",
        "PersistVisionRange",
        "ScryerVisionRange",
        "StealthWardCap",
        "IncreasedWardRange",
        "RechargeTime",
    ] {
        r.opt(name);
    }
    Ok(())
}

pub fn novelty(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Other, r.name, None);
    for name in ["APPerStack", "ADPerStack", "HPPerStack", "PercentSizeIncrease", "MaxStack", "CalloutThreshold"] {
        r.opt(name);
    }
    out.review(format!("{}: the text says it does nothing; its numbers belong to one champion", r.name));
    Ok(())
}
