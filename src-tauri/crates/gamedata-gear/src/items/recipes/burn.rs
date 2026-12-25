//! Mage damage over time, and damage that grows the longer a fight lasts.

use gamedata::gear::{Condition, DamageFilter, GearStat, On, Ramp, RampBy, Trigger, UtilityKind};
use gamedata::kit::{HitKind, Scope, Stat};

use crate::calc::{constant, mul};
use crate::make::*;

pub fn inflame(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BurnDuration")?;
    // The tooltip shows the whole burn as the per-second figure times three.
    let total = constant(r.v("BurnFlatDamagePerSecond")? * seconds);
    let burn = hit(HitKind::Magic, total, "BurnFlatDamagePerSecond");
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![over(burn, seconds)]);
    out.utility(UtilityKind::Jungle, r.name, Some(r.num("MonsterDamageBonus")?));
    r.opt("TickFrequency");
    Ok(())
}

pub fn torment(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BurnDuration")?;
    let total = r.of_target(Stat::Health, r.v("BurnPercentHealthDamage")? * seconds);
    let burn = hit(HitKind::Magic, total, "BurnPercentHealthDamage");
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![over(burn, seconds)]);
    r.opt("TickFrequency");
    r.opt("MonsterDamageCap");
    r.opt("MaxDamageHPThreshold");
    r.opt("MaxStackNumber");
    r.opt("BuffCounterDuration");
    Ok(())
}

/// More damage for every second in combat, up to a cap.
fn rising(r: &Reader, out: &mut Out, per_second: &str, cap: &str) -> Read<f64> {
    let most = r.v(cap)?;
    let full = most / r.v(per_second)?;
    let ramp = Ramp { by: RampBy::CombatSeconds, from: 0.0, to: full, least: 0.0 };
    let effect = amplify(constant(most), DamageFilter::All, None, Some(ramp));
    out.piece(r.name, Trigger::Always, On::Owner, vec![effect]);
    r.opt("BuffCounterDuration");
    Ok(full)
}

pub fn suffering(r: &Reader, out: &mut Out) -> Read<()> {
    rising(r, out, "DamageIncreasePerSecond", "DamageIncreaseMax").map(|_| ())
}

pub fn madness(r: &Reader, out: &mut Out) -> Read<()> {
    r.opt("SecondsInCombat");
    rising(r, out, "DamageIncreasePerSecond", "DamageIncreaseMax").map(|_| ())
}

pub fn void_corruption(r: &Reader, out: &mut Out) -> Read<()> {
    let full = rising(r, out, "EternityDamageIncreasePerSecond", "EternityDamageIncreaseMax")?;
    let vamp = r.split_num("VampAmountMelee", "VampAmountRanged")?;
    let drain = vec![grant(GearStat::Omnivamp, vamp, None)];
    out.piece(r.name, Trigger::Always, On::Owner, drain).when(Condition::InCombat(full));
    r.opt("SecondsInCombat");
    Ok(())
}

pub fn void_infusion(r: &Reader, out: &mut Out) -> Read<()> {
    let amount = r.of(Stat::Health, Scope::Bonus, r.v("HealthToAPConversionPercent")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::AbilityPower, amount)]);
    r.opt("MaxAPMultiplier");
    Ok(())
}

pub fn baleful_blaze(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BurnDuration")?;
    let total = mul(r.calc("BurnDamagePerSecondCalc")?, constant(seconds));
    let burn = hit(HitKind::Magic, total, "BurnDamagePerSecondCalc");
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![over(burn, seconds)]);
    out.utility(UtilityKind::Waveclear, r.name, Some(r.calc("MinionBurnCalc")?));
    out.utility(UtilityKind::Jungle, r.name, Some(r.calc("MonsterBurnCalc")?));
    r.opt("TickFrequency");
    Ok(())
}

pub fn blackfire(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.v("APPerStack")?;
    let seconds = r.v("BurnDuration")?;
    let gain = vec![multiply(GearStat::AbilityPower, Scope::Total, share)];
    // One stack per champion or big monster burning.
    let stacks = stacking(5.0, Some(seconds), gain, Vec::new());
    out.piece(r.name, Trigger::AbilityHit, On::Owner, vec![stacks]);
    Ok(())
}

pub fn cinderbloom(r: &Reader, out: &mut Out) -> Read<()> {
    let more = r.num("SpellItemDamageAmp")?;
    let below = r.v("HealthThreshold")?;
    let effect = amplify(more, DamageFilter::MagicAndTrue, None, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![effect]).when(Condition::TargetBelow(below));
    r.opt("DamageOverTimeAmp");
    Ok(())
}

pub fn vile_decay(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("DebuffDuration")?;
    let cut = vec![shred(None, Some(r.v("ShredPerStack")?), true, seconds)];
    let stacks = stacking(r.v("MaxStacks")?, Some(seconds), cut, Vec::new());
    let cooldown = r.num("InternalCD")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![stacks]).cooldown(cooldown);
    out.review(format!("{}: only abilities that deal magic damage set it off", r.name));
    Ok(())
}
