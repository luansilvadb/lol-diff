//! Single bursts: comets, procs and the item actives that deal damage.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, On, Refund, Refunded, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Dash, HitKind, Timing, When};

use crate::calc::{constant, mul};
use crate::make::*;

pub fn echo(r: &Reader, out: &mut Out) -> Read<()> {
    let first = r.hit(HitKind::Magic, "Damage")?;
    let echoes = r.v("MaxCharges")?;
    let mut rest = first.clone();
    rest.formula = mul(rest.formula, constant(r.v("RepeatDamageReduction")?));
    rest.count = echoes - 1.0;
    // The other echoes only come back to the same target when no one else is near.
    rest.when = When::IfCondition;
    let cooldown = r.cooldown()?;
    let effects = vec![damage(first.clone()), damage(rest)];
    out.piece(r.name, Trigger::AbilityHit, On::Target, effects).cooldown(cooldown.clone());
    let reach = r.v("MissileRange")?;
    let spread = out.piece(r.name, Trigger::AbilityHit, On::Splash, vec![damage(first)]);
    spread.cooldown(cooldown).radius(reach).targets = Some(constant(echoes - 1.0));
    r.calc("SingleTargetMax")?;
    Ok(())
}

fn single(r: &Reader, out: &mut Out, kind: HitKind, value: &str, trigger: Trigger) -> Read<()> {
    let proc = r.hit(kind, value)?;
    out.piece(r.name, trigger, On::Target, vec![damage(proc)]).cooldown(r.cooldown()?);
    Ok(())
}

pub fn bullseye(r: &Reader, out: &mut Out) -> Read<()> {
    single(r, out, HitKind::Magic, "DamageAmount", Trigger::Damage)?;
    // "Attacks reduce this cooldown by 1 second" is only in the text.
    let back = Effect::Refund(Refund { what: Refunded::Itself, seconds: Some(constant(1.0)), share: None });
    out.piece(r.name, Trigger::Attack, On::Owner, vec![back]);
    Ok(())
}

pub fn revved(r: &Reader, out: &mut Out) -> Read<()> {
    single(r, out, HitKind::Magic, "DamageAmount", Trigger::Damage)
}

pub fn squall(r: &Reader, out: &mut Out) -> Read<()> {
    let mut bolt = r.hit(HitKind::Magic, "SquallDamage")?;
    let delay = r.v("DelayDuration")?;
    bolt.timing = Timing::Every { interval: delay, seconds: Some(constant(delay)) };
    let trigger = Trigger::HealthDealt { share: r.v("DamageThreshold")?, window: r.v("WindowDuration")? };
    out.piece(r.name, trigger, On::Target, vec![damage(bolt)]).cooldown(r.cooldown()?);
    r.opt("RangedProcDamageMod");
    r.opt("ProcMoveSpeedDuration");
    Ok(())
}

pub fn hatefog(r: &Reader, out: &mut Out) -> Read<()> {
    let tick = r.hit(HitKind::Magic, "GroundBurnDamagePerTickTooltipOnly")?;
    let seconds = r.v("GroundDuration")?;
    let cut = r.calc("MagicResistanceShred")?.value(1, 1, &|_| 0.0);
    let effects = vec![every(tick, 1.0, Some(seconds)), shred(None, Some(cut), false, seconds)];
    let reach = r.v("AOESize")?;
    // A champion keeps one zone at a time.
    out.piece(r.name, Trigger::UltimateHit, On::Area, effects).radius(reach).cooldown_each(constant(seconds));
    r.opt("MaxRadius");
    r.opt("BaseDamage");
    r.opt("APRatio");
    Ok(())
}

pub fn scorn(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::UltimateHaste, r.num("UltimateHaste")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    Ok(())
}

pub fn hypershot(r: &Reader, out: &mut Out) -> Read<()> {
    let effect = amplify(r.num("DamageAmp")?, DamageFilter::All, Some(r.v("BuffDuration")?), None);
    let from = r.v("SnipeRange")?;
    out.piece(r.name, Trigger::AbilityHit, On::Owner, vec![effect]).when(Condition::TargetBeyond(from));
    Ok(())
}

pub fn focus(r: &Reader, out: &mut Out) -> Read<()> {
    r.opt("Cooldown");
    r.opt("VisionDuration");
    out.utility(UtilityKind::Vision, r.name, Some(r.num("VisionRadius")?));
    r.opt("SecondaryBuffDuration");
    r.opt("ItemCooldown");
    Ok(())
}

pub fn supersonic(r: &Reader, out: &mut Out) -> Read<()> {
    let missiles = r.hit(HitKind::Magic, "FireboltDamage")?;
    let dash = Effect::Dash(Dash { distance: None, blink: false });
    let cooldown = r.cooldown()?;
    out.piece(r.name, Trigger::Active, On::Area, vec![damage(missiles)]).active().cooldown(cooldown.clone());
    out.piece(r.name, Trigger::Active, On::Owner, vec![dash]).active().cooldown(cooldown);
    Ok(())
}

pub fn lightning_bolt(r: &Reader, out: &mut Out) -> Read<()> {
    let shock = r.hit(HitKind::Magic, "ActiveDamage")?;
    let effects = vec![damage(shock), slow(r.v("SlowAmount")?, r.v("SlowDuration")?)];
    out.piece(r.name, Trigger::Active, On::Target, effects).active().cooldown(r.cooldown()?);
    Ok(())
}

pub fn mana_made_real(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("Duration")?;
    let more = r.calc("ManaCalc")?;
    let haste = constant(r.v("CooldownTick")? * 100.0);
    let effects = vec![
        amplify(more.clone(), DamageFilter::Abilities, Some(seconds), None),
        grant(GearStat::HealShieldPower, more, Some(seconds)),
        grant(GearStat::BasicHaste, haste, Some(seconds)),
    ];
    out.piece(r.name, Trigger::Active, On::Owner, effects).active().cooldown(r.cooldown()?);
    let cost = r.v("ManaCostIncrease")?;
    out.review(format!("{}: spells cost {} times the mana while it lasts", r.name, 1.0 + cost));
    r.opt("OverflowAddition");
    r.opt("OverflowRevert");
    Ok(())
}

pub fn rimefrost(r: &Reader, out: &mut Out) -> Read<()> {
    let chill = vec![slow(r.v("SlowAmount")?, r.v("SlowDuration")?)];
    out.piece(r.name, Trigger::AbilityHit, On::Target, chill);
    Ok(())
}

pub fn spelldance(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = r.calc("MoveSpeedAmount")?;
    let run = vec![boost(BoostStat::FlatMoveSpeed, speed, Some(r.v("StackDuration")?))];
    out.piece(r.name, Trigger::MagicDamage, On::Owner, run);
    out.review(format!("{}: true damage triggers it too", r.name));
    r.opt("MaxStacks");
    r.opt("MovespeedToGrant");
    r.opt("MaxMovespeedTooltip");
    r.opt("ItemCooldown");
    Ok(())
}

/// Two hits on a champion in quick succession: part of their health, and a shield.
pub fn ever_rising_moon(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.calc("MaxHealthDamageCalc")?;
    let health = r.of_target(gamedata::kit::Stat::Health, 1.0);
    let blow = hit(HitKind::Physical, mul(share, health), "MaxHealthDamageCalc");
    // The text's "ShieldSplit" is this calculation, whose name the file kept only hashed.
    let value = hit(HitKind::Shield, r.calc("{d02ea590}")?, "ShieldSplit");
    let guard = shield(value, DamageFilter::All, Some(r.v("ShieldDuration")?));
    let second = Trigger::NthHit { hits: 2, window: Some(r.v("WindowDuration")?) };
    let cooldown = r.cooldown()?;
    out.piece(r.name, second, On::Target, vec![damage(blow)]).cooldown(cooldown.clone());
    out.piece(r.name, second, On::Owner, vec![guard]).cooldown(cooldown);
    Ok(())
}
