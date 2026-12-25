//! Mana turned into other stats, and the items that grow by it until they transform.

use gamedata::gear::{GearStat, Growth, GrowthEvent, On, Source, Trigger, UtilityKind};
use gamedata::kit::{Charges, Factor, Formula, HitKind, Scope, Stat};

use crate::calc::{constant, factor, scale};
use crate::make::*;

pub fn manaflow(r: &Reader, out: &mut Out) -> Read<()> {
    let per_charge = r.v("ManaPerCharge")?;
    let (stored, recharge) = (r.v("ManaChargeMaxAmmo")?, r.v("ManaChargeAmmoCD")?);
    let max = r.v("MaxMana")?;
    let mut sources = vec![
        Source { event: GrowthEvent::AbilityHit, units: per_charge },
        // Champions count twice.
        Source { event: GrowthEvent::ChampionHit, units: per_charge * 2.0 },
    ];
    if r.text.contains("Attacks and Abilities") {
        sources.push(Source { event: GrowthEvent::Attack, units: per_charge });
    }
    // Spending every charge on a champion as soon as it is there, from a full bar.
    let charges_needed = (max / (per_charge * 2.0) - stored).max(0.0);
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::Mana, constant(1.0), None)],
        max: Some(max),
        sources,
        charges: Some(Charges { max: stored.round() as u8, recharge: vec![recharge] }),
        seconds_to_max: Some(charges_needed * recharge),
        ..Default::default()
    });
    r.opt("TakedownMana");
    r.opt("InternalCDPerCastID");
    Ok(())
}

fn bonus_mana() -> Formula {
    factor(Factor::Stacks("BonusMana".to_string()))
}

/// Each Awe turns mana into its own stat.
pub fn awe(r: &Reader, out: &mut Out) -> Read<()> {
    let effect = if r.has("BonusADFromMana") {
        convert(GearStat::AttackDamage, r.calc("BonusADFromMana")?)
    } else if r.has("BonusHPFromMana") {
        convert(GearStat::Health, r.calc("BonusHPFromMana")?)
    } else {
        convert(GearStat::AbilityPower, scale(bonus_mana(), r.v("APFromMana")?))
    };
    // Seraph's tooltip shows the same conversion through this calculation.
    r.calc("BonusAPCalc").ok();
    out.piece(r.name, Trigger::Always, On::Owner, vec![effect]);
    Ok(())
}

pub fn harmony(r: &Reader, out: &mut Out) -> Read<()> {
    // The calculation is in percent points.
    let amount = scale(r.calc("BonusHSPCalc")?, 0.01);
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::HealShieldPower, amount)]);
    Ok(())
}

pub fn shock(r: &Reader, out: &mut Out) -> Read<()> {
    let strike = r.hit(HitKind::Physical, "OnHitDamage")?;
    out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(strike)]);
    let value = r.split_calc("MeleeItemCalcValue", "RangedItemCalcValue")?;
    let surge = vec![damage(hit(HitKind::Physical, value, "MeleeItemCalcValue"))];
    out.piece(r.name, Trigger::AbilityHit, On::Target, surge);
    r.opt("PerCastIDLockout");
    for name in [
        "BonusADManaRatioTOOLTIPONLY",
        "OnHitManaRatioTOOLTIPONLY",
        "AbilityTADRatio",
        "AbilityManaRatioRangedTOOLTIPONLY",
        "AbilityManaRatioMeleeTOOLTIPONLY",
    ] {
        r.opt(name);
    }
    Ok(())
}

pub fn consonance(r: &Reader, out: &mut Out) -> Read<()> {
    let healed = hit(HitKind::Heal, r.calc("ManaToHeal")?, "ManaToHeal");
    let reach = r.v("AllyRangeCheck")?;
    out.piece(r.name, Trigger::Every { seconds: 1.0 }, On::Ally, vec![damage(healed)]).radius(reach);
    r.opt("PercentManaToHeal");
    r.opt("AllyCombatDuration");
    out.review(format!("{}: heals the lowest ally, only while in combat", r.name));
    Ok(())
}

pub fn enlighten(r: &Reader, out: &mut Out) -> Read<()> {
    let total = r.of(Stat::Mana, Scope::Total, r.v("ManaRestorePercent")?);
    out.utility(UtilityKind::LaneSustain, r.name, Some(total));
    r.opt("RestorationDuration");
    Ok(())
}
