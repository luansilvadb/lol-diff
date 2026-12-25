//! Sorcery's minor runes.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Refund, Refunded, Source};
use gamedata::gear::{Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Charges, HitKind, Scope};

use crate::calc::{constant, scale};
use crate::make::*;

pub fn axiom_arcanist(r: &Reader, out: &mut Out) -> Read<()> {
    let more = amplify(r.num("DamageAmp")?, DamageFilter::Ultimate, None, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]);
    // Written in percent.
    let share = constant(r.v("UltimateRefundBase")? / 100.0);
    let refund = Refund { what: Refunded::Ultimate, seconds: None, share: Some(share) };
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![Effect::Refund(refund)]);
    let area = r.v("AOEAmp")?;
    out.review(format!("{}: area ultimates get {area} only, and its heals and shields grow too", r.name));
    Ok(())
}

pub fn manaflow(r: &Reader, out: &mut Out) -> Read<()> {
    let step = r.v("ManaIncrease")?;
    let steps = r.v("MaxManaIncrease")? / step;
    let cooldown = r.v("Cooldown")?;
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::Mana, constant(step), None)],
        max: Some(steps),
        sources: vec![Source { event: GrowthEvent::AbilityHit, units: 1.0 }],
        charges: Some(Charges { max: 1, recharge: vec![cooldown] }),
        seconds_to_max: Some((steps - 1.0) * cooldown),
        ..Growth::default()
    });
    let back = counted("MissingMana", r.v("PercentManaRestore")?);
    let every = Trigger::Every { seconds: r.v("PercentManaRestoreCooldown")? };
    let restore = vec![Effect::Restore { mana: back }];
    out.piece(r.name, every, On::Owner, restore).when(Condition::AtLeast(steps));
    Ok(())
}

pub fn nimbus_cloak(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = Some(r.v("Duration")?);
    let low = r.v("LowCDMSBoost")?;
    let middle = r.v("{1c32110c}")?;
    let high = r.v("HighCDMSBoost")?;
    // Each step adds what it has over the one before.
    let steps = [(0.0, low), (r.v("{2fd68801}")?, middle - low), (r.v("{b0d06764}")?, high - middle)];
    for (cooldown, amount) in steps {
        let speed = boost(BoostStat::MoveSpeed, constant(amount), lasts);
        let piece = out.piece(r.name, Trigger::SummonerCast, On::Owner, vec![speed]);
        if cooldown > 0.0 {
            piece.when(Condition::SummonerCooldownAtLeast(cooldown));
        }
    }
    out.review(format!("{}: the speed fades over its duration", r.name));
    Ok(())
}

pub fn transcendence(r: &Reader, out: &mut Out) -> Read<()> {
    let level = |name: &str| r.v(name).map(|v| v.round() as u8);
    for (from, amount) in [("LevelToTurnOn", "HasteBonus1"), ("LevelToTurnOn2", "HasteBonus2")] {
        // Haste is written as a share of 100 here.
        let haste = grant(GearStat::AbilityHaste, scale(r.num(amount)?, 100.0), None);
        out.piece(r.name, Trigger::Always, On::Owner, vec![haste]).when(Condition::MinLevel(level(from)?));
    }
    let share = Some(r.num("KillCooldownRefund")?);
    let refund = Refund { what: Refunded::BasicAbilities, seconds: None, share };
    let takedown = out.piece(r.name, Trigger::Takedown, On::Owner, vec![Effect::Refund(refund)]);
    takedown.when(Condition::MinLevel(level("LevelToTurnOn3")?));
    Ok(())
}

pub fn celerity(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = grant(GearStat::MoveSpeedPercent, r.num("PercentMS")?, None);
    let stronger = multiply(GearStat::MoveSpeed, Scope::Bonus, r.v("PercentHasteMod")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![speed, stronger]);
    Ok(())
}

pub fn absolute_focus(r: &Reader, out: &mut Out) -> Read<()> {
    let force = grant(GearStat::AdaptiveForce, r.calc("AdaptiveForceCalc")?, None);
    let healthy = Condition::OwnerAbove(r.v("HealthPercent")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![force]).when(healthy);
    r.opt("MinAdaptive");
    r.opt("MaxAdaptive");
    Ok(())
}

pub fn scorch(r: &Reader, out: &mut Out) -> Read<()> {
    let fire = r.hit(HitKind::Magic, "DamageCalc")?;
    let later = over(fire, r.v("DotDuration")?);
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![later]).cooldown(r.num("BurnlockoutDuration")?);
    r.opt("Damage");
    r.opt("DamageMax");
    Ok(())
}

pub fn waterwalking(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = grant(GearStat::MoveSpeed, r.num("MovementSpeed")?, None);
    let force = grant(GearStat::AdaptiveForce, r.calc("AdaptiveForceCalc")?, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![speed, force]).when(Condition::InRiver);
    out.utility(UtilityKind::Mobility, r.name, None);
    r.opt("MinAdaptive");
    r.opt("MaxAdaptive");
    Ok(())
}

/// How many times Gathering Storm is listed to grow: an hour of game.
const STORMS: u8 = 6;

pub fn gathering_storm(r: &Reader, out: &mut Out) -> Read<()> {
    let every = r.v("UpdateAfterMinutes")?;
    let step = r.v("AdaptiveAP")?;
    // The k-th time it grows by k steps.
    for k in 1..=STORMS {
        let k = f64::from(k);
        let more = grant(GearStat::AdaptiveForce, constant(step * k), None);
        let after = Condition::AfterMinutes(every * k);
        out.piece(r.name, Trigger::Always, On::Owner, vec![more]).when(after);
    }
    // The AD figure is the same force as attack damage.
    r.opt("AdaptiveAD");
    Ok(())
}
