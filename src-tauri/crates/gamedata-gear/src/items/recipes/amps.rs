//! Damage raised, penetration and armour shredded, stats turned into other stats.

use gamedata::gear::{Condition, DamageFilter, GearStat, On, Ramp, RampBy, Trigger};
use gamedata::kit::{BoostStat, HitKind, Scope, Stat};

use crate::calc::{clamp, constant, mul};
use crate::make::*;
use crate::written;

pub fn giant_slayer(r: &Reader, out: &mut Out) -> Read<()> {
    let ramp = Ramp { by: RampBy::TargetBonusHealth, from: 0.0, to: r.v("MaxBonusHealth")?, least: 0.0 };
    let more = amplify(r.num("MaxBonusDamagePercent")?, DamageFilter::All, None, Some(ramp));
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]);
    Ok(())
}

pub fn magnification(r: &Reader, out: &mut Out) -> Read<()> {
    let ramp = Ramp { by: RampBy::Distance, from: 0.0, to: r.v("MaxRange")?, least: 0.0 };
    let more = amplify(r.num("MaxDamageAmp")?, DamageFilter::Attacks, None, Some(ramp));
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]);
    Ok(())
}

pub fn arcane_aim(r: &Reader, out: &mut Out) -> Read<()> {
    let reach = boost(BoostStat::AttackRange, r.num("ExtraRange")?, Some(r.v("Duration")?));
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![reach]);
    Ok(())
}

pub fn magical_opus(r: &Reader, out: &mut Out) -> Read<()> {
    let more = multiply(GearStat::AbilityPower, Scope::Total, r.v("APAmp")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]);
    Ok(())
}

pub fn unmake(r: &Reader, out: &mut Out) -> Read<()> {
    let weak = expose(r.num("DamageAmp")?, DamageFilter::Magic, None);
    out.piece(r.name, Trigger::Always, On::Around, vec![weak]).radius(r.v("Radius")?).one_at_a_time();
    Ok(())
}

pub fn tyranny(r: &Reader, out: &mut Out) -> Read<()> {
    let amount = r.of(Stat::Health, Scope::Bonus, r.v("HPToADPercentage")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::AttackDamage, amount)]);
    Ok(())
}

/// Attack damage raised by a share that grows as the owner's health drops.
pub fn retribution(r: &Reader, out: &mut Out) -> Read<()> {
    let full_at = r.v("MissingHealthThreshold")?;
    let share = r.of(Stat::AttackDamage, Scope::Total, r.v("MissingHealthAD")?);
    let missing = r.of(Stat::MissingHealthFraction, Scope::Total, 1.0 / full_at);
    let amount = mul(share, clamp(missing, None, Some(1.0)));
    r.calc("RemainingHealthThreshold")?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::AttackDamage, amount)]);
    Ok(())
}

pub fn claws_that_catch(r: &Reader, out: &mut Out) -> Read<()> {
    let amount = r.calc("BonusAD")?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::AttackDamage, amount)]);
    Ok(())
}

pub fn dragonforce(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::BasicHaste, r.num("AHBase")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    Ok(())
}

pub fn focused_will(r: &Reader, out: &mut Out) -> Read<()> {
    let base = r.v("SpellDamageIncrease")?;
    let seconds = r.v("StackDuration")?;
    let gain = vec![amplify(constant(base), DamageFilter::Abilities, Some(seconds), None)];
    let stacks = stacking(r.v("StackCount")?, Some(seconds), gain, Vec::new());
    // One cast that keeps hitting adds a stack only this often.
    out.piece(r.name, Trigger::AbilityHit, On::Owner, vec![stacks]).per_cast = r.opt("CastIDLockout");
    Ok(())
}

pub fn carve(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("DebuffDuration")?;
    let cut = vec![shred(Some(r.v("ShredPerStack")?), None, true, seconds)];
    let stacks = stacking(r.v("MaxStacks")?, Some(seconds), cut, Vec::new());
    out.piece(r.name, Trigger::PhysicalDamage, On::Target, vec![stacks]).one_at_a_time();
    Ok(())
}

pub fn fervor(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = boost(BoostStat::FlatMoveSpeed, r.calc("MSBonusSplit")?, Some(r.v("MoveSpeedDuration")?));
    out.piece(r.name, Trigger::PhysicalDamage, On::Owner, vec![speed]);
    Ok(())
}

pub fn bitter_cold(r: &Reader, out: &mut Out) -> Read<()> {
    let chill = vec![slow(r.v("SlowAmount")?, r.v("SlowDuration")?)];
    let below = r.v("SlowThreshold")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, chill).when(Condition::TargetBelow(below));
    Ok(())
}

pub fn lightshield_strike(r: &Reader, out: &mut Out) -> Read<()> {
    let crit = gamedata::gear::Effect::Crit { share: r.v("CritModifier")?, true_bonus: 0.0, attacks: 1 };
    let heal = r.calc("{01099b16}")?;
    // The calculation halves the attack damage part for a ranged owner; the missing health is whole.
    let missing = r.of(Stat::MissingHealth, Scope::Total, r.v("MissingHealthHeal")?);
    let healed = crate::calc::add(heal, missing);
    let cooldown = r.cooldown()?;
    let kept = gamedata::gear::Effect::ExcessHealth { seconds: written::LIGHTSHIELD_EXCESS.value };
    let effects = vec![crit, damage(hit(HitKind::Heal, healed, "HealBaseADRatio")), kept];
    out.piece(r.name, Trigger::Attack, On::Owner, effects).cooldown_each(cooldown);
    Ok(())
}

/// Cuts the shields the target holds or gets.
pub fn shield_reaver(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("DebuffDuration")?;
    let share = r.v(if r.ranged { "ShieldShredRange" } else { "ShieldShred" })? / 100.0;
    // One cut covers the shields already held and those gained while it lasts.
    let cut = gamedata::gear::Effect::ShieldBreak { amount: constant(share), seconds };
    out.piece(r.name, Trigger::Damage, On::Target, vec![cut]).one_at_a_time();
    Ok(())
}

/// More damage to shields: one that takes half as much again holds two thirds of what it says.
pub fn crack_the_shell(r: &Reader, out: &mut Out) -> Read<()> {
    let more = r.calc("ShieldAmp")?.value(1, 1, &|_| 0.0);
    let lost = more / (1.0 + more);
    let seconds = written::CRACKED_FOR.value;
    let cut = gamedata::gear::Effect::ShieldBreak { amount: constant(lost), seconds };
    out.piece(r.name, Trigger::Damage, On::Target, vec![cut]);
    out.review(format!("{}: only the owner's damage breaks more, and the damage of allies counts here too", r.name));
    // The extra damage is that part of the shield, however it is broken.
    let why = format!("heals the owner for {:.0}% of each shield the owner breaks, which no word tells", lost * 100.0);
    out.unresolved(r.name, &why);
    Ok(())
}

pub fn ultimate_haste(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::UltimateHaste, r.num("UltimateHaste")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    Ok(())
}

pub fn opening_barrage(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("Duration")?;
    let crit = gamedata::gear::Effect::Crit {
        share: r.v("CritModifier")?,
        true_bonus: r.v("BonusTrueDamage")?,
        attacks: r.v("NumberOfAttacks")?.round() as u8,
    };
    // The attack speed goes when the empowered attacks are spent.
    let count = r.v("NumberOfAttacks")?.round() as u8;
    let speed = boost(BoostStat::AttackSpeed, r.num("BonusAS")?, None);
    let effects = vec![for_attacks(count, Some(seconds), vec![speed]), crit];
    out.piece(r.name, Trigger::UltimateCast, On::Owner, effects).cooldown(r.cooldown()?);
    Ok(())
}

pub fn transcendence(r: &Reader, out: &mut Out) -> Read<()> {
    let back = gamedata::gear::Effect::Refund(gamedata::gear::Refund {
        what: gamedata::gear::Refunded::BasicAbilities,
        seconds: None,
        share: Some(r.num("CDRAmount")?),
    });
    out.piece(r.name, Trigger::Attack, On::Owner, vec![back]);
    Ok(())
}
