//! Single bursts: comets, procs and the item actives that deal damage.

use gamedata::gear::{Amplify, Condition, DamageFilter, Effect, GearStat, On, Refund, Refunded, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Dash, HitKind};

use crate::calc::{constant, mul};
use crate::make::*;
use crate::written;

pub fn echo(r: &Reader, out: &mut Out) -> Read<()> {
    let first = r.hit(HitKind::Magic, "Damage")?;
    let echoes = r.v("MaxCharges")?;
    let mut rest = first.clone();
    rest.formula = mul(rest.formula, constant(r.v("RepeatDamageReduction")?));
    // With nobody else in reach, the other echoes come back to the same target: each enemy the
    // splash does reach takes one of them away.
    rest.count = echoes - 1.0;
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
    let seconds = Some(constant(written::BULLSEYE_REFUND.value));
    let back = Effect::Refund(Refund { what: Refunded::Itself, seconds, share: None });
    out.piece(r.name, Trigger::Attack, On::Owner, vec![back]);
    Ok(())
}

pub fn revved(r: &Reader, out: &mut Out) -> Read<()> {
    single(r, out, HitKind::Magic, "DamageAmount", Trigger::Damage)
}

pub fn squall(r: &Reader, out: &mut Out) -> Read<()> {
    let bolt = r.hit(HitKind::Magic, "SquallDamage")?;
    let delay = r.v("DelayDuration")?;
    let trigger = Trigger::HealthDealt { share: r.v("DamageThreshold")?, window: r.v("WindowDuration")? };
    let cooldown = r.cooldown()?;
    let strike = vec![delayed(delay, vec![damage(bolt.clone())])];
    out.piece(r.name, trigger, On::Target, strike).cooldown(cooldown.clone());
    // A target that dies first lets it go at once, on whoever is near.
    let burst = out.piece(r.name, trigger, On::Splash, vec![damage(bolt)]);
    burst.cooldown(cooldown).when(Condition::TargetDiesWithin(delay)).radius(written::SQUALL_RADIUS.value);
    Ok(())
}

pub fn hatefog(r: &Reader, out: &mut Out) -> Read<()> {
    let tick = r.hit(HitKind::Magic, "GroundBurnDamagePerTickTooltipOnly")?;
    let seconds = r.v("GroundDuration")?;
    let cut = r.calc("MagicResistanceShred")?.value(1, 1, &|_| 0.0);
    let burn = every(tick, written::HATEFOG_TICK.value, Some(seconds));
    let effects = vec![burn, shred(None, Some(cut), false, seconds)];
    let reach = r.v("AOESize")?;
    let most = r.v("MaxRadius")?;
    out.review(format!("{}: the zone grows with the ultimate's damage, up to {most} units", r.name));
    // A champion keeps one zone at a time, whoever made it.
    let zone = out.piece(r.name, Trigger::UltimateHit, On::Area, effects);
    zone.radius(reach).cooldown_each(constant(seconds)).one_at_a_time();
    Ok(())
}

pub fn scorn(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::UltimateHaste, r.num("UltimateHaste")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    Ok(())
}

// The owner's damage to a marked enemy is raised.
fn mark(r: &Reader, seconds: f64) -> Read<Effect> {
    let amount = r.num("DamageAmp")?;
    Ok(Effect::Mark(Amplify { amount, of: DamageFilter::All, seconds: Some(seconds), ramp: None, area: None }))
}

pub fn hypershot(r: &Reader, out: &mut Out) -> Read<()> {
    let marked = mark(r, r.v("BuffDuration")?)?;
    let from = r.v("SnipeRange")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![marked]).when(Condition::TargetBeyond(from));
    Ok(())
}

/// Setting off Hypershot marks the other champions around its target too.
pub fn focus(r: &Reader, out: &mut Out) -> Read<()> {
    let marked = mark(r, r.v("SecondaryBuffDuration")?)?;
    let (from, around) = (r.v("SnipeRange")?, r.v("VisionRadius")?);
    let piece = out.piece(r.name, Trigger::AbilityHit, On::Splash, vec![marked]);
    piece.when(Condition::TargetBeyond(from)).radius(around).cooldown(r.num("ItemCooldown")?);
    out.utility(UtilityKind::Vision, r.name, Some(r.num("VisionRadius")?));
    Ok(())
}

pub fn supersonic(r: &Reader, out: &mut Out) -> Read<()> {
    let missiles = r.hit(HitKind::Magic, "FireboltDamage")?;
    let dash = Effect::Dash(Dash { distance: Some(written::ROCKETBELT_DASH.value), blink: false });
    let cooldown = r.cooldown()?;
    out.piece(r.name, Trigger::Active, On::Area, vec![damage(missiles)]).active().cooldown(cooldown.clone());
    out.piece(r.name, Trigger::Active, On::Owner, vec![dash, Effect::ResetAttack]).active().cooldown(cooldown);
    Ok(())
}

pub fn lightning_bolt(r: &Reader, out: &mut Out) -> Read<()> {
    let shock = r.hit(HitKind::Magic, "ActiveDamage")?;
    let effects = vec![damage(shock), slow(r.v("SlowAmount")?, r.v("SlowDuration")?)];
    let piece = out.piece(r.name, Trigger::Active, On::Target, effects);
    piece.active().cooldown(r.cooldown()?);
    piece.range = r.record.aimed;
    Ok(())
}

pub fn mana_made_real(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("Duration")?;
    let more = r.calc("ManaCalc")?;
    let effects = vec![
        amplify(more.clone(), DamageFilter::Abilities, Some(seconds), None),
        grant(GearStat::HealShieldPower, more, Some(seconds)),
        grant(GearStat::BasicCooldownRate, r.num("CooldownTick")?, Some(seconds)),
        grant(GearStat::ManaCostPercent, r.num("ManaCostIncrease")?, Some(seconds)),
    ];
    let piece = out.piece(r.name, Trigger::Active, On::Owner, effects);
    piece.active().when(Condition::UsesMana).cooldown(r.cooldown()?);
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
    let hits = written::ECLIPSE_HITS.value.round() as u8;
    let second = Trigger::NthHit { hits, window: Some(r.v("WindowDuration")?) };
    let cooldown = r.cooldown()?;
    out.piece(r.name, second, On::Target, vec![damage(blow)]).cooldown(cooldown.clone());
    out.piece(r.name, second, On::Owner, vec![guard]).cooldown(cooldown);
    Ok(())
}
