//! Sorcery's keystones.

use gamedata::gear::{DamageFilter, Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, HitKind, When};

use crate::calc::scale;
use crate::make::*;

pub fn aery(r: &Reader, out: &mut Out) -> Read<()> {
    let pounce = Effect::Adaptive(r.hit(HitKind::Magic, "DamageCalc")?);
    out.piece(r.name, Trigger::Hit, On::Target, vec![pounce]);
    let guard = r.hit(HitKind::Shield, "ShieldCalc")?;
    let guard = shield(guard, DamageFilter::All, Some(r.v("ShieldDuration")?));
    out.piece(r.name, Trigger::Support, On::Ally, vec![guard]);
    out.unresolved(r.name, "the time Aery takes to come back, its real cooldown, is not in the game files");
    Ok(())
}

pub fn comet(r: &Reader, out: &mut Out) -> Read<()> {
    let near = r.hit(HitKind::Magic, "DamageCalc")?;
    // Up to this much more the farther it flies.
    let mut far = near.clone();
    far.formula = scale(far.formula, 1.0 + r.v("MaxDamageAmp")?);
    far.when = When::AtBest;
    let effects = vec![Effect::Adaptive(near), Effect::Adaptive(far)];
    let piece = out.piece(r.name, Trigger::AbilityHit, On::Target, effects);
    piece.cooldown(r.calc("CooldownCalc")?).range(r.v("MaxRange")?);
    // Older refunds on hitting abilities; the text no longer tells of them.
    for stale in ["PercentRefund", "DotPercentRefund", "AoEPercentRefund"] {
        r.opt(stale);
    }
    Ok(())
}

pub fn phase_rush(r: &Reader, out: &mut Out) -> Read<()> {
    let trigger = Trigger::HealthDealt { share: r.v("DamageThreshold")?, window: r.v("Window")? };
    let lasts = Some(r.v("Duration")?);
    let speed = boost(BoostStat::MoveSpeed, r.calc("MoveSpeedCalc")?, lasts);
    let steady = grant(GearStat::SlowResist, r.num("SlowResist")?, lasts);
    out.piece(r.name, trigger, On::Owner, vec![speed, steady]).cooldown(r.calc("CooldownCalc")?);
    r.opt("HasteMax");
    Ok(())
}

pub fn deathfire_touch(r: &Reader, out: &mut Out) -> Read<()> {
    let interval = 1.0 / r.v("TicksPerSecond")?;
    let lasts = Some(r.v("Duration")?);
    // The calculation is what a second of burning deals.
    let mut tick = r.hit(HitKind::Magic, "DamageCalc")?;
    tick.formula = scale(tick.formula, interval);
    let mut late = tick.clone();
    late.formula = scale(late.formula, 1.0 + r.v("DamageMultiplier")?);
    late.when = When::AtBest;
    let burn = vec![every(tick, interval, lasts), every(late, interval, lasts)];
    out.piece(r.name, Trigger::AbilityHit, On::Target, burn);
    out.review(format!(
        "{}: the larger figure starts after {} s of burning; area abilities burn {} s",
        r.name,
        r.v("TimeToAmp")?,
        r.v("AoEDuration")?
    ));
    r.opt("DotDuration");
    Ok(())
}
