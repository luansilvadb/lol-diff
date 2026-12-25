//! Energy built by moving and attacking, and what is built up to be let go on an attack.

use gamedata::gear::{Effect, GearStat, GrowthEvent, On, Refund, Refunded, Source, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, HitKind, Stat, When};

use crate::calc::{clamp, constant};
use crate::make::*;

pub fn sharpshooter(r: &Reader, out: &mut Out) -> Read<()> {
    let damage = hit(HitKind::Magic, r.num("BonusDamage")?, "BonusDamage");
    let reach = r.of(Stat::AttackRange, gamedata::kit::Scope::Total, r.v("RangePercentIncrease")?);
    let reach = clamp(reach, None, Some(r.v("MaxRangeIncrease")?));
    let effects = vec![on_hit(damage), boost(BoostStat::AttackRange, reach, None)];
    out.piece(r.name, Trigger::Energized, On::Target, effects);
    Ok(())
}

pub fn bolt(r: &Reader, out: &mut Out) -> Read<()> {
    let damage = r.hit(HitKind::Magic, "TotalProcDamage")?;
    out.piece(r.name, Trigger::Energized, On::Target, vec![on_hit(damage)]);
    let speed = boost(BoostStat::MoveSpeed, r.num("BuffStrength")?, Some(r.v("BuffDuration")?));
    out.piece(r.name, Trigger::Energized, On::Owner, vec![speed]);
    Ok(())
}

pub fn electrospark(r: &Reader, out: &mut Out) -> Read<()> {
    let damage = hit(HitKind::Magic, r.num("ChainDamage")?, "ChainDamage");
    let bounces = r.calc("BounceCount")?;
    let jump = r.v("BounceRange")?;
    let chain = out.piece(r.name, Trigger::Energized, On::Area, vec![on_hit(damage)]);
    chain.radius(jump).targets = Some(bounces);
    out.utility(UtilityKind::Waveclear, r.name, Some(r.num("NonChampChainDamage")?));
    Ok(())
}

pub fn electroshock(r: &Reader, out: &mut Out) -> Read<()> {
    let energy = r.v("BonusEnergizedStacks")?;
    out.piece(r.name, Trigger::Attack, On::Owner, vec![Effect::Charge { energy }]);
    Ok(())
}

pub fn firmament(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.split("PercentCurrentHPMelee", "PercentCurrentHPRanged")? / 100.0;
    let damage = hit(HitKind::Physical, r.of_target(Stat::CurrentHealth, share), "PercentCurrentHPMelee");
    let lethality = r.split_num("LethalityBonusModMelee", "LethalityBonusModRanged")?;
    let seconds = r.v("LethalityBonusDuration")?;
    out.piece(r.name, Trigger::EnergizedOrAbility, On::Target, vec![on_hit(damage)]);
    let pierce = vec![grant(GearStat::Lethality, lethality, Some(seconds))];
    out.piece(r.name, Trigger::EnergizedOrAbility, On::Owner, pierce);
    Ok(())
}

/// Critical chance earned one attack at a time, kept for the match.
pub fn practice_makes_lethal(r: &Reader, out: &mut Out) -> Read<()> {
    // The values are in percent points.
    let step = r.calc("CritPerStackCalc")?;
    let most = r.v("CritMax")? / 100.0;
    let each = step.value(1, 1, &|_| 0.0) / 100.0;
    out.growth.push(gamedata::gear::Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::CritChance, constant(each), None)],
        max: Some((most / each).ceil()),
        sources: vec![Source { event: GrowthEvent::Attack, units: 1.0 }],
        ..Default::default()
    });
    Ok(())
}

pub fn flurry(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = boost(BoostStat::AttackSpeed, r.num("ASMod")?, Some(r.v("ASDuration")?));
    out.piece(r.name, Trigger::Attack, On::Owner, vec![speed]).cooldown(r.cooldown()?);
    let refund = Effect::Refund(Refund { what: Refunded::Itself, seconds: Some(r.num("AACDR")?), share: None });
    out.piece(r.name, Trigger::Attack, On::Owner, vec![refund]);
    // A critical strike gives back more, which the plain refund above leaves out.
    out.review(format!("{}: critical strikes give back {} seconds instead", r.name, r.v("CritCDR")?));
    Ok(())
}

pub fn shipwrecker(r: &Reader, out: &mut Out) -> Read<()> {
    let mut damage = r.hit(HitKind::Physical, "MaxDamageCalc")?;
    damage.when = When::IfCondition;
    let rebuild = r.num("DurationToMaxStack")?;
    out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(damage)]).cooldown(rebuild);
    let speed = r.num("MaxMovementSpeed")?;
    let moving = boost(BoostStat::FlatMoveSpeed, speed.clone(), None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![moving]);
    out.utility(UtilityKind::OutOfCombatSpeed, r.name, Some(speed));
    // Full momentum is 100 units; the damage above is at that.
    r.v("MaxStacks")?;
    r.v("BonusDamagePerStack")?;
    r.v("MaxStacksADRatio")?;
    Ok(())
}
