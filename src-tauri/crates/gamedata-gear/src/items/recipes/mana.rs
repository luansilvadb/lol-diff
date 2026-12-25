//! Mana turned into other stats, and the items that grow by it until they transform.

use gamedata::gear::{GearStat, Growth, GrowthEvent, On, Source, Trigger, UtilityKind};
use gamedata::kit::{Charges, HitKind, Scope, Stat};

use crate::calc::{constant, scale};
use crate::make::*;
use crate::written;

pub fn manaflow(r: &Reader, out: &mut Out) -> Read<()> {
    let per_charge = r.v("ManaPerCharge")?;
    let (stored, recharge) = (r.v("ManaChargeMaxAmmo")?, r.v("ManaChargeAmmoCD")?);
    let max = r.v("MaxMana")?;
    let champion = per_charge * written::MANAFLOW_CHAMPION.value;
    let mut sources = vec![
        Source { event: GrowthEvent::AbilityHit, units: per_charge },
        Source { event: GrowthEvent::ChampionHit, units: champion },
    ];
    if r.text.contains("Attacks and Abilities") {
        sources.push(Source { event: GrowthEvent::Attack, units: per_charge });
    }
    // Spending every charge on a champion as soon as it is there, from a full bar.
    let charges_needed = (max / champion - stored).max(0.0);
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::Mana, constant(1.0), None)],
        max: Some(max),
        sources,
        charges: Some(Charges { max: stored.round() as u8, recharge: vec![recharge] }),
        seconds_to_max: Some(charges_needed * recharge),
        per_cast: r.opt("InternalCDPerCastID"),
        ..Default::default()
    });
    Ok(())
}

/// Each Awe turns mana into its own stat.
pub fn awe(r: &Reader, out: &mut Out) -> Read<()> {
    let effect = if r.has("BonusADFromMana") {
        convert(GearStat::AttackDamage, r.calc("BonusADFromMana")?)
    } else if r.has("BonusHPFromMana") {
        convert(GearStat::Health, r.calc("BonusHPFromMana")?)
    } else {
        convert(GearStat::AbilityPower, r.of(Stat::Mana, Scope::Bonus, r.v("APFromMana")?))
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
    let piece = out.piece(r.name, Trigger::AbilityHit, On::Target, surge);
    piece.per_cast = r.opt("PerCastIDLockout");
    Ok(())
}

pub fn consonance(r: &Reader, out: &mut Out) -> Read<()> {
    let healed = hit(HitKind::Heal, r.calc("ManaToHeal")?, "ManaToHeal");
    let reach = r.v("AllyRangeCheck")?;
    let beat = Trigger::Every { seconds: written::CONSONANCE_TICK.value };
    out.piece(r.name, beat, On::Ally, vec![damage(healed)]).radius(reach);
    out.review(format!("{}: heals the lowest ally, only while in combat", r.name));
    Ok(())
}

pub fn enlighten(r: &Reader, out: &mut Out) -> Read<()> {
    let total = r.of(Stat::Mana, Scope::Total, r.v("ManaRestorePercent")?);
    out.utility(UtilityKind::LaneSustain, r.name, Some(total));
    Ok(())
}
