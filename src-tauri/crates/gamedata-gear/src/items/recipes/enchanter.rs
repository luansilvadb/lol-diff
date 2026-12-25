//! What healing and shielding an ally sets off, and the actives aimed at allies.

use gamedata::gear::{Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, Factor, HitKind, Stat, Timing};

use crate::calc::{constant, factor};
use crate::make::*;

pub fn sanctify(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("Duration")?;
    let bolt = hit(HitKind::Magic, r.num("OnHitMin")?, "OnHitMin");
    let speed = ally_boost(BoostStat::AttackSpeed, r.num("AttackSpeedMin")?, Some(seconds));
    let effects = vec![speed, Effect::Lasting { seconds, effects: vec![on_hit(bolt)] }];
    out.piece(r.name, Trigger::Support, On::OwnerAndAlly, effects);
    Ok(())
}

pub fn starlit_grace(r: &Reader, out: &mut Out) -> Read<()> {
    let chain = Effect::Chain { heal: r.v("ChainHeal")?, shield: r.v("ChainShield")? };
    let reach = r.v("EffectRange")?;
    out.piece(r.name, Trigger::Support, On::Allies, vec![chain]).radius(reach);
    r.opt("SingleHeal");
    r.opt("SingleShield");
    Ok(())
}

pub fn soul_siphon(r: &Reader, out: &mut Out) -> Read<()> {
    let name = "SoulCharges".to_string();
    let store = Effect::Store { share: r.v("DamageStorageRate")?, cap: r.calc("MaxCharges")?, name: name.clone() };
    out.piece(r.name, Trigger::Damage, On::Owner, vec![store]);
    let share = r.v("ChargeToHealConversion")?;
    let healed = crate::calc::scale(factor(Factor::Stacks(name)), share);
    let heal = vec![damage(hit(HitKind::Heal, healed, "ChargeToHealConversion"))];
    out.piece(r.name, Trigger::Support, On::Ally, heal);
    r.opt("MinimumHealToTrigger");
    Ok(())
}

pub fn rapids(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = Some(r.v("BuffDuration")?);
    let effects = vec![
        grant(GearStat::AbilityPower, r.num("APMod")?, seconds),
        grant(GearStat::AbilityHaste, r.num("AHMod")?, seconds),
    ];
    out.piece(r.name, Trigger::Support, On::OwnerAndAlly, effects);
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
    out.piece(r.name, Trigger::Impair, On::Allies, vec![aura]).radius(reach);
    r.opt("ASDuration");
    r.opt("EnemyDetectRange");
    Ok(())
}

pub fn intervention(r: &Reader, out: &mut Out) -> Read<()> {
    // The delay before the beam lands is only in the text.
    let delay = Timing::Every { interval: 2.5, seconds: Some(constant(2.5)) };
    let mut healed = hit(HitKind::Heal, r.calc("HealAmount")?, "HealAmount");
    healed.timing = delay.clone();
    let mut burn = hit(HitKind::True, r.of_target(Stat::Health, r.v("DamageToChampions")?), "DamageToChampions");
    burn.timing = delay;
    let (radius, range) = (r.v("AOESize")?, r.v("CastRange")?);
    let cooldown = r.cooldown()?;
    let allies = out.piece(r.name, Trigger::Active, On::Allies, vec![damage(healed)]);
    allies.active().radius(radius).range(range).cooldown(cooldown.clone());
    let foes = out.piece(r.name, Trigger::Active, On::Area, vec![damage(burn)]);
    foes.active().radius(radius).range(range).cooldown(cooldown);
    r.opt("DiminishedEffect");
    r.opt("DiminishedTimer");
    out.review(format!("{}: a second beam within a few seconds is weaker", r.name));
    Ok(())
}

pub fn purify(r: &Reader, out: &mut Out) -> Read<()> {
    let free = Effect::Cleanse { suppression: false, airborne: false };
    let healed = damage(hit(HitKind::Heal, r.calc("AmountToHeal")?, "AmountToHeal"));
    out.piece(r.name, Trigger::Active, On::Ally, vec![free, healed]).active().cooldown(r.cooldown()?);
    r.opt("CleanseCooldown");
    Ok(())
}

pub fn devotion(r: &Reader, out: &mut Out) -> Read<()> {
    let value = hit(HitKind::Shield, r.calc("ShieldAmount")?, "ShieldAmount");
    let effects = vec![shield(value, gamedata::gear::DamageFilter::All, Some(r.v("ShieldDuration")?))];
    let reach = r.v("ShieldRange")?;
    out.piece(r.name, Trigger::Active, On::Allies, effects).active().radius(reach).cooldown(r.cooldown()?);
    r.opt("DiminishedEffectMulitplier");
    r.opt("DiminishedTimer");
    out.review(format!("{}: the shield's size is by the receiving ally's level", r.name));
    Ok(())
}

pub fn first_light(r: &Reader, out: &mut Out) -> Read<()> {
    // Base mana regeneration counts in wholes: 1 is 100%.
    let regen = factor(Factor::Stacks("BaseManaRegenPercent".to_string()));
    let power = crate::calc::scale(regen.clone(), r.v("APPerManaRegen")?);
    let heals = crate::calc::scale(regen, r.v("HSPowerPerManaRegen")?);
    let effects = vec![convert(GearStat::AbilityPower, power), convert(GearStat::HealShieldPower, heals)];
    out.piece(r.name, Trigger::Always, On::Owner, effects);
    Ok(())
}

pub fn life_from_death(r: &Reader, out: &mut Out) -> Read<()> {
    let healed = hit(HitKind::Heal, r.calc("TotalHealAmount")?, "TotalHealAmount");
    out.piece(r.name, Trigger::Takedown, On::OwnerAndAlly, vec![damage(healed)]).cooldown(r.cooldown()?);
    r.opt("ItemCooldown");
    r.opt("TakedownWindow");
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
    r.opt("MovementSpeedBonus");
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
    out.piece(r.name, Trigger::Immobilize, On::Target, mark);
    Ok(())
}
