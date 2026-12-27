//! Resolve's minor runes.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Source};
use gamedata::gear::{Trigger, UtilityKind};
use gamedata::kit::{HitKind, Scope, Stat, Timing};

use crate::calc::{add, by_level, constant, mul};
use crate::make::*;

pub fn demolish(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Structures, r.name, Some(r.calc("DamageCalc")?));
    Ok(())
}

pub fn font_of_life(r: &Reader, out: &mut Out) -> Read<()> {
    let heal = damage(r.hit(HitKind::Heal, "BaseHeal")?);
    out.piece(r.name, Trigger::Impair, On::OwnerAndAlly, vec![heal]).cooldown(r.cooldown()?);
    out.review(format!("{}: the ally healed is the most wounded one nearby", r.name));
    Ok(())
}

pub fn shield_bash(r: &Reader, out: &mut Out) -> Read<()> {
    let base = by_level(r.v("ProcBaseMin")?, r.v("ProcBaseMax")?);
    let health = r.of(Stat::Health, Scope::Bonus, r.v("BonusHealthRatio")? / 100.0);
    let shield = counted("NewShieldAmount", r.v("ShieldRatio")? / 100.0);
    let mut bash = hit(HitKind::Magic, add(add(base, health), shield), "ShieldBash");
    bash.timing = Timing::NextAttack;
    let effects = vec![gauge("NewShieldAmount"), Effect::Adaptive(bash)];
    out.piece(r.name, Trigger::Shielded, On::Target, effects);
    let after = r.v("ProcDuration")?;
    out.unresolved(r.name, &format!("the attack has to come within {after} s of that shield running out"));
    Ok(())
}

pub fn conditioning(r: &Reader, out: &mut Out) -> Read<()> {
    let flat =
        [grant(GearStat::Armor, r.num("ArmorBase")?, None), grant(GearStat::MagicResist, r.num("MRBase")?, None)];
    let share = r.v("ExtraResist")?;
    let mut effects = flat.to_vec();
    effects.push(multiply(GearStat::Armor, Scope::Total, share));
    effects.push(multiply(GearStat::MagicResist, Scope::Total, share));
    let late = Condition::AfterMinutes(r.v("MinutesRequired")?);
    out.piece(r.name, Trigger::Always, On::Owner, effects).when(late);
    Ok(())
}

pub fn second_wind(r: &Reader, out: &mut Out) -> Read<()> {
    let amount = if r.has("RegenFlatMax") {
        // Both parts grow with the health missing; the share is in percent points.
        let flat = mul(r.calc("RegenFlatMax")?, r.of(Stat::MissingHealthFraction, Scope::Total, 1.0));
        out.review(format!("{}: the flat part is taken to grow evenly with the health missing", r.name));
        add(flat, r.of(Stat::MissingHealth, Scope::Total, r.v("RegenPercent")? / 100.0))
    } else {
        r.of(Stat::MissingHealth, Scope::Total, r.v("RegenPercentMax")?)
    };
    let heal = hit(HitKind::Heal, amount, "SecondWind");
    let slow = over(heal, r.v("RegenSeconds")?);
    out.piece(r.name, Trigger::DamageTaken, On::Owner, vec![slow]);
    Ok(())
}

pub fn bone_plating(r: &Reader, out: &mut Out) -> Read<()> {
    let less = r.calc("BlockCalc")?;
    let count = r.v("BlockCount")?.round() as u8;
    let plate = block(DamageFilter::All, less, Some(r.v("BlockDuration")?), Some(count));
    out.piece(r.name, Trigger::DamageTaken, On::Owner, vec![plate]).cooldown(r.cooldown()?);
    Ok(())
}

pub fn overgrowth(r: &Reader, out: &mut Out) -> Read<()> {
    let per_tier = r.v("UnitsPerTier")?;
    let health = grant(GearStat::Health, r.num("FlatHealthPerTier")?, None);
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![health],
        sources: vec![Source { event: GrowthEvent::MinionDeathNearby, units: 1.0 / per_tier }],
        ..Growth::default()
    });
    let more = multiply(GearStat::Health, Scope::Total, r.v("ThresholdMaxHealthRatio")?);
    let enough = Condition::AtLeast(r.v("ThresholdUnits")? / per_tier);
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]).when(enough);
    Ok(())
}

pub fn revitalize(r: &Reader, out: &mut Out) -> Read<()> {
    let base = grant(GearStat::HealShieldPower, r.num("HealShieldPower")?, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![base]);
    // Both written in percent.
    let extra = constant(r.v("ExtraAmp")? / 100.0);
    let low = r.v("HealthCutOff")? / 100.0;
    // Power already raises what the owner gives themselves, so this is only the receiving side.
    let received = vec![grant(GearStat::HealingReceived, extra, None)];
    out.piece(r.name, Trigger::Always, On::Owner, received).when(Condition::OwnerBelow(low));
    // What is given to another who is low grows for that cast alone, which no piece can hold.
    let why = format!("heals and shields given to a unit below {:.0}% health are that much larger", low * 100.0);
    out.unresolved(r.name, &why);
    Ok(())
}

pub fn unflinching(r: &Reader, out: &mut Out) -> Read<()> {
    let lingers = Some(r.v("Duration")?);
    let armor = grant(GearStat::Armor, r.num("ResistMax")?, lingers);
    let resist = grant(GearStat::MagicResist, r.num("ResistMax")?, lingers);
    out.piece(r.name, Trigger::Controlled, On::Owner, vec![armor, resist]);
    Ok(())
}
