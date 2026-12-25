//! Health that grows, drains around the owner, and the actives of tanks.

use gamedata::gear::{Condition, Effect, GearStat, Growth, GrowthEvent, On, Source, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, HitKind, Scope, Stat};

use crate::calc::{clamp, constant};
use crate::make::*;
use crate::written;

pub fn anguish(r: &Reader, out: &mut Out) -> Read<()> {
    let drain = r.hit(HitKind::Magic, "DrainCalc")?;
    // The healing is a multiple of what the drain dealt.
    let back = r.of(Stat::DamageDealt, Scope::Total, r.v("HealMultiplier")?);
    r.calc("HealCalc")?;
    let pulse = Trigger::Every { seconds: r.v("Cooldown")? };
    let effects = vec![damage(drain), damage(hit(HitKind::Heal, back, "HealCalc"))];
    let reach = r.v("DrainRange")?;
    out.piece(r.name, pulse, On::Around, effects).radius(reach);
    Ok(())
}

pub fn colossal_consumption(r: &Reader, out: &mut Out) -> Read<()> {
    let strike = r.hit(HitKind::Physical, "DamageCalc")?;
    // The charge builds while the champion is near, on the way into the fight.
    let near = r.calc("TotalDemolishTime")?.value(1, 1, &|_| 0.0);
    let cooldown = r.num("PerTargetCooldown")?;
    out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(strike)]).cooldown_each(cooldown);
    out.review(format!("{}: taken as charged on the way in, which takes {near} s near the champion", r.name));
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::Health, r.calc("ProcHealthGain")?, None)],
        sources: vec![Source { event: GrowthEvent::ChampionHit, units: 1.0 }],
        per_target_cooldown: Some(r.v("PerTargetCooldown")?),
        ..Default::default()
    });
    r.calc("DamageProcCalc")?;
    Ok(())
}

pub fn goliath(r: &Reader, _: &mut Out) -> Read<()> {
    // Size only: nothing a fight counts.
    r.v("HealthSizeThreshold")?;
    r.v("SizeAmount")?;
    r.v("SizeCap")?;
    Ok(())
}

pub fn warmogs_heart(r: &Reader, out: &mut Out) -> Read<()> {
    let tick = r.hit(HitKind::Heal, "TotalHealing")?;
    let calm = Trigger::OutOfCombat { seconds: r.v("OOCTimerChampion")? };
    let needed = r.v("HealthThreshold")?;
    let healing = vec![every(tick, r.v("SecondsPerHeal")?, None)];
    out.piece(r.name, calm, On::Owner, healing).when(Condition::BonusHealthAtLeast(needed));
    out.utility(UtilityKind::LaneSustain, r.name, Some(r.calc("TotalHealingTooltip")?));
    Ok(())
}

pub fn warmogs_vitality(r: &Reader, out: &mut Out) -> Read<()> {
    // The share applies to the health from items, which is what the bonus health is here.
    let more = multiply(GearStat::Health, Scope::Bonus, r.v("HPAmp")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]);
    out.review(format!("{}: only health from items counts towards it", r.name));
    Ok(())
}

pub fn timeless(r: &Reader, out: &mut Out) -> Read<()> {
    let max = r.v("MaxStacks")?;
    let seconds = r.v("SecondsPerStack")?;
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![
            grant(GearStat::Health, r.num("HealthPerStack")?, None),
            grant(GearStat::Mana, r.num("ManaPerStack")?, None),
            grant(GearStat::AbilityPower, r.num("APPerStack")?, None),
        ],
        max: Some(max),
        sources: vec![Source { event: GrowthEvent::Second, units: 1.0 / seconds }],
        seconds_to_max: Some(max * seconds),
        at_max: vec![Effect::LevelUp { levels: 1 }],
        ..Default::default()
    });
    Ok(())
}

pub fn eternity(r: &Reader, out: &mut Out) -> Read<()> {
    let mana = counted("DamageTaken", r.v("EternityManaRestore")?);
    let restore = vec![gauge("DamageTaken"), Effect::Restore { mana }];
    out.piece(r.name, Trigger::DamageTaken, On::Owner, restore);
    let spent = counted("ManaSpent", r.v("EternityHealthRestore")?);
    let healed = clamp(spent, None, Some(r.v("EternityMaxHealPerCast")?));
    let heal = vec![gauge("ManaSpent"), damage(hit(HitKind::Heal, healed, "EternityHealthRestore"))];
    out.piece(r.name, Trigger::Cast, On::Owner, heal).cooldown(constant(r.v("EternityCDPerCast")?));
    Ok(())
}

pub fn inspiring_speech(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = ally_boost(BoostStat::MoveSpeed, r.num("ActiveMoveSpeed")?, Some(r.v("BuffDuration")?));
    let reach = r.v("ItemRange")?;
    let run = out.piece(r.name, Trigger::Active, On::Allies, vec![speed]);
    run.active().radius(reach).cooldown(r.cooldown()?).one_at_a_time();
    out.review(format!("{}: {ONE_BUFF}", r.name));
    Ok(())
}

pub fn cryocombustion(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::UltimateHaste, r.num("UltimateHaste")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    Ok(())
}

pub fn frostfire_tempest(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("Duration")?;
    let storm = hit(HitKind::Magic, r.num("DamagePerSecond")?, "DamagePerSecond");
    let burn = every(storm, written::FROSTFIRE_TICK.value, Some(seconds));
    let effects = vec![burn, slow(r.v("SlowAmount")?, seconds)];
    let reach = r.v("StormRadius")?;
    out.piece(r.name, Trigger::UltimateCast, On::Around, effects).radius(reach).cooldown(r.cooldown()?);
    let ready = r.v("ReadyDuration")?;
    out.review(format!("{}: the storm waits up to {ready} s for a champion to come near", r.name));
    Ok(())
}

pub fn pledge(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Other, r.name, None);
    Ok(())
}

pub fn sacrifice(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.num("DamageRedirection")?;
    let reach = r.v("TetherRange")?;
    let healthy = Condition::OwnerAbove(r.v("DamageRedirectionThreshold")?);
    // It stands the whole time over what the ally takes.
    let shared = out.piece(r.name, Trigger::Always, On::Ally, vec![Effect::Redirect { share }]);
    // Nobody is protected by two of them.
    shared.range(reach).when(healthy).one_at_a_time();
    out.review(format!("{}: true damage is not redirected", r.name));
    let back = r.of(Stat::DamageDealt, Scope::Total, r.v("AllyHealingConversion")?);
    let heal = vec![damage(hit(HitKind::Heal, back, "AllyHealingConversion"))];
    out.piece(r.name, Trigger::AllyDamage, On::Owner, heal).range(reach);
    out.review(format!("{}: only with the chosen ally nearby", r.name));
    Ok(())
}
