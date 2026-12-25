//! What healing and shielding an ally sets off, and the actives aimed at allies.

use gamedata::gear::{Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, HitKind, Stat};

use crate::calc::constant;
use crate::make::*;
use crate::written;

pub fn sanctify(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("Duration")?;
    let bolt = hit(HitKind::Magic, r.num("OnHitMin")?, "OnHitMin");
    let speed = boost(BoostStat::AttackSpeed, r.num("AttackSpeedMin")?, Some(seconds));
    let effects = vec![speed, Effect::Lasting { seconds, effects: vec![on_hit(bolt)] }];
    out.piece(r.name, Trigger::Support, On::OwnerAndAlly, effects).one_at_a_time();
    out.review(format!("{}: {ONE_BUFF}", r.name));
    Ok(())
}

pub fn starlit_grace(r: &Reader, out: &mut Out) -> Read<()> {
    let chain = Effect::Chain {
        heal: r.v("ChainHeal")?,
        shield: r.v("ChainShield")?,
        alone_heal: r.v("SingleHeal")?,
        alone_shield: r.v("SingleShield")?,
    };
    let reach = r.v("EffectRange")?;
    // The chain starts from the one helped and never lands on the owner.
    out.piece(r.name, Trigger::Support, On::Ally, vec![chain]).radius(reach);
    Ok(())
}

pub fn soul_siphon(r: &Reader, out: &mut Out) -> Read<()> {
    let name = "SoulCharges".to_string();
    let store = Effect::Store { share: r.v("DamageStorageRate")?, cap: r.calc("MaxCharges")?, name: name.clone() };
    // What is stored is spent by the heal that uses it.
    out.piece(r.name, Trigger::Damage, On::Owner, vec![store]);
    let share = r.v("ChargeToHealConversion")?;
    let healed = counted(&name, share);
    let heal = vec![damage(hit(HitKind::Heal, healed, "ChargeToHealConversion")), Effect::Empty { name }];
    out.piece(r.name, Trigger::Support, On::Ally, heal);
    Ok(())
}

pub fn rapids(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = Some(r.v("BuffDuration")?);
    let effects = vec![
        grant(GearStat::AbilityPower, r.num("APMod")?, seconds),
        grant(GearStat::AbilityHaste, r.num("AHMod")?, seconds),
    ];
    out.piece(r.name, Trigger::Support, On::OwnerAndAlly, effects).one_at_a_time();
    out.review(format!("{}: {ONE_BUFF}", r.name));
    Ok(())
}

pub fn fanfare(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.calc("BuffDuration")?;
    let mut speed = boost(BoostStat::FlatMoveSpeed, r.num("MoveSpeed")?, None);
    let mut aura = ally_boost(BoostStat::AttackSpeed, r.calc("AuraAttackSpeed")?, None);
    for effect in [&mut speed, &mut aura] {
        if let Effect::Boost(boost) = effect {
            boost.duration = Some(seconds.clone());
        }
    }
    out.piece(r.name, Trigger::Impair, On::Owner, vec![speed]);
    let reach = r.v("AuraRange")?;
    out.piece(r.name, Trigger::Impair, On::Allies, vec![aura]).radius(reach).one_at_a_time();
    Ok(())
}

pub fn intervention(r: &Reader, out: &mut Out) -> Read<()> {
    let delay = written::INTERVENTION_DELAY.value;
    let healed = hit(HitKind::Heal, r.calc("HealAmount")?, "HealAmount");
    let burn = hit(HitKind::True, r.of_target(Stat::Health, r.v("DamageToChampions")?), "DamageToChampions");
    let (radius, range) = (r.v("AOESize")?, r.v("CastRange")?);
    let cooldown = r.cooldown()?;
    // The figure is the part lost, of the heal and of the damage alike.
    let (again, left) = (r.v("DiminishedTimer")?, 1.0 - r.v("DiminishedEffect")?);
    out.review(format!("{}: the heal is by the receiving ally's level", r.name));
    let allies = out.piece(r.name, Trigger::Active, On::Allies, vec![delayed(delay, vec![damage(healed)])]);
    allies.active().radius(radius).range(range).cooldown(cooldown.clone()).less_after(again, left);
    let foes = out.piece(r.name, Trigger::Active, On::Area, vec![delayed(delay, vec![damage(burn)])]);
    foes.active().radius(radius).range(range).cooldown(cooldown).less_after(again, left);
    Ok(())
}

pub fn purify(r: &Reader, out: &mut Out) -> Read<()> {
    let free = Effect::Cleanse { suppression: false, airborne: false };
    let healed = damage(hit(HitKind::Heal, r.calc("AmountToHeal")?, "AmountToHeal"));
    let piece = out.piece(r.name, Trigger::Active, On::Ally, vec![free, healed]);
    piece.active().cooldown(r.cooldown()?);
    piece.range = r.record.aimed;
    out.review(format!("{}: it can be cast on the owner too, and heals by the target's level", r.name));
    Ok(())
}

pub fn devotion(r: &Reader, out: &mut Out) -> Read<()> {
    let value = hit(HitKind::Shield, r.calc("ShieldAmount")?, "ShieldAmount");
    let effects = vec![decaying(value, gamedata::gear::DamageFilter::All, r.v("ShieldDuration")?)];
    let reach = r.v("ShieldRange")?;
    // Unlike the Intervention's, this figure is the part that is left.
    let (again, left) = (r.v("DiminishedTimer")?, r.v("DiminishedEffectMulitplier")?);
    let shield = out.piece(r.name, Trigger::Active, On::Allies, effects);
    shield.active().radius(reach).cooldown(r.cooldown()?).less_after(again, left);
    out.review(format!("{}: the shield's size is by the receiving ally's level", r.name));
    Ok(())
}

pub fn first_light(r: &Reader, out: &mut Out) -> Read<()> {
    // Base mana regeneration counts in wholes: 1 is 100%.
    let power = counted("BaseManaRegenPercent", r.v("APPerManaRegen")?);
    let heals = counted("BaseManaRegenPercent", r.v("HSPowerPerManaRegen")?);
    let effects = vec![convert(GearStat::AbilityPower, power), convert(GearStat::HealShieldPower, heals)];
    out.piece(r.name, Trigger::Always, On::Owner, effects);
    Ok(())
}

pub fn life_from_death(r: &Reader, out: &mut Out) -> Read<()> {
    let healed = hit(HitKind::Heal, r.calc("TotalHealAmount")?, "TotalHealAmount");
    // The nova heals every ally it spreads over.
    out.piece(r.name, Trigger::Takedown, On::Allies, vec![damage(healed)]).cooldown(r.cooldown()?);
    Ok(())
}

pub fn hexcharged(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::UltimateHaste, r.num("UltimateHaste")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    Ok(())
}

pub fn overdrive(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = Some(r.v("HasteDuration")?);
    let attack = r.split("BonusASMelee", "BonusASRanged")? / 100.0;
    let movement = r.split("BonusMSMelee", "BonusMSRanged")? / 100.0;
    let effects = vec![
        boost(BoostStat::AttackSpeed, constant(attack), seconds),
        boost(BoostStat::MoveSpeed, constant(movement), seconds),
    ];
    out.piece(r.name, Trigger::UltimateCast, On::Owner, effects).cooldown(r.cooldown()?);
    Ok(())
}

pub fn control(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::AbilityHaste, r.num("ImmobilizingAbilityAH")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste).when(gamedata::gear::Condition::ImmobilizingAbility);
    Ok(())
}

pub fn command(r: &Reader, out: &mut Out) -> Read<()> {
    let more = r.num("DamageAmp")?;
    let seconds = Some(r.v("DamageAmpDuration")?);
    let mark = vec![expose(more, gamedata::gear::DamageFilter::All, seconds)];
    out.piece(r.name, Trigger::Immobilize, On::Target, mark).one_at_a_time();
    Ok(())
}
