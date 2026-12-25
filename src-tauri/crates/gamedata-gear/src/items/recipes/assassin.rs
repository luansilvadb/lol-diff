//! Takedown rewards, ambushes, lethality actives and execution.

use gamedata::gear::{
    Condition, Effect, GearStat, Growth, GrowthEvent, On, Refund, Refunded, Source, Trigger, UtilityKind,
};
use gamedata::kit::{BoostStat, HitKind, Timing};

use crate::calc::{constant, scale};
use crate::make::*;

pub fn death(r: &Reader, out: &mut Out) -> Read<()> {
    let kill = vec![Effect::Execute { below: r.num("ExecuteThreshold")? }];
    out.piece(r.name, Trigger::Damage, On::Target, kill);
    Ok(())
}

pub fn taxes(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Gold, r.name, Some(r.num("GoldAmount")?));
    Ok(())
}

pub fn flux(r: &Reader, out: &mut Out) -> Read<()> {
    // The calculation is in percent points.
    let share = scale(r.calc("UltimateRefund")?, 0.01);
    let back = Effect::Refund(Refund { what: Refunded::Ultimate, seconds: None, share: Some(share) });
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![back]);
    r.opt("ResetWindow");
    Ok(())
}

/// Attack damage after a champion dies, more for each one killed before.
pub fn eminence(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BuffDuration")?;
    let base = vec![grant(GearStat::AttackDamage, r.calc("BaseADBonus")?, Some(seconds))];
    out.piece(r.name, Trigger::Takedown, On::Owner, base);
    let per_kill = vec![grant(GearStat::AttackDamage, r.calc("{619bce2f}")?, Some(seconds))];
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: per_kill,
        sources: vec![Source { event: GrowthEvent::Takedown, units: 1.0 }],
        ..Default::default()
    });
    r.opt("TakedownWindow");
    Ok(())
}

pub fn shaped_charge(r: &Reader, out: &mut Out) -> Read<()> {
    let charge = r.hit(HitKind::True, "AbilityDamageCalc")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![damage(charge)]).cooldown(r.cooldown()?);
    r.opt("RangeModifier");
    r.opt("AbilityDamageRangeMod");
    Ok(())
}

pub fn sabotage(r: &Reader, out: &mut Out) -> Read<()> {
    let mut blow = r.hit(HitKind::True, "DamageCalc")?;
    blow.timing = Timing::Over(r.num("DoTDuration")?);
    out.utility(UtilityKind::Structures, r.name, Some(blow.formula));
    r.opt("TakedownWindow");
    r.opt("BuffDuration");
    Ok(())
}

pub fn nightstalker(r: &Reader, out: &mut Out) -> Read<()> {
    let strike = r.hit(HitKind::True, "ProcDamage")?;
    let unseen = r.v("OutOfVisionDuration")?;
    out.piece(r.name, Trigger::Attack, On::Target, vec![damage(strike)]).when(Condition::Unseen(unseen));
    r.opt("AttackReadyDuration");
    Ok(())
}

pub fn blackout(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Vision, r.name, Some(constant(r.effect(2)?)));
    for name in ["Cooldown", "MeleeDamage", "RangedDamage"] {
        r.opt(name);
    }
    r.calc("TotalWardDamage")?;
    Ok(())
}

pub fn haunt(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::OutOfCombatSpeed, r.name, Some(r.calc("OOCMS")?));
    Ok(())
}

pub fn wraith_step(r: &Reader, out: &mut Out) -> Read<()> {
    // The values are percent points.
    let speed = r.split("MeleeItemCalcValueB", "RangedItemCalcValueB")? / 100.0;
    let seconds = r.calc("Duration")?;
    let run = boost(BoostStat::MoveSpeed, constant(speed), None);
    let mut run = vec![run];
    if let Some(Effect::Boost(boost)) = run.first_mut() {
        boost.duration = Some(seconds);
    }
    out.piece(r.name, Trigger::Active, On::Owner, run).active().cooldown(r.cooldown()?);
    r.opt("CombatTimer");
    Ok(())
}

pub fn famine(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = r.split_calc("HasteFromADMelee", "HasteFromADRanged")?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![grant(GearStat::AbilityHaste, haste, None)]);
    Ok(())
}

pub fn feast(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("OmnivampDuration")?;
    let drain = vec![grant(GearStat::Omnivamp, r.num("OmnivampOnTakedown")?, Some(seconds))];
    out.piece(r.name, Trigger::Takedown, On::Owner, drain);
    r.opt("TakedownWindow");
    Ok(())
}
