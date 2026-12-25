//! Sorcery's keystones.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, HitKind};

use crate::calc::{constant, scale};
use crate::make::*;
use crate::written;

pub fn aery(r: &Reader, out: &mut Out) -> Read<()> {
    let away = constant(written::AERY_AWAY.value);
    let pounce = Effect::Adaptive(r.hit(HitKind::Magic, "DamageCalc")?);
    out.piece(r.name, Trigger::Hit, On::Target, vec![pounce]).cooldown(away.clone());
    let guard = r.hit(HitKind::Shield, "ShieldCalc")?;
    let guard = shield(guard, DamageFilter::All, Some(r.v("ShieldDuration")?));
    out.piece(r.name, Trigger::Support, On::Ally, vec![guard]).cooldown(away);
    out.review(format!("{}: the time before it can be sent again is an estimate", r.name));
    Ok(())
}

pub fn comet(r: &Reader, out: &mut Out) -> Read<()> {
    let base = r.hit(HitKind::Magic, "DamageCalc")?;
    // It hits harder the farther it flies: the near and the far half of the way, each at its middle.
    let (full, most) = (r.v("MaxRange")?, r.v("MaxDamageAmp")?);
    let cooldown = r.calc("CooldownCalc")?;
    let halves = [(1.0, Condition::TargetWithin(full / 2.0)), (3.0, Condition::TargetBeyond(full / 2.0))];
    for (quarters, side) in halves {
        let mut flown = base.clone();
        flown.formula = scale(flown.formula, 1.0 + most * quarters / 4.0);
        let piece = out.piece(r.name, Trigger::AbilityHit, On::Area, vec![Effect::Adaptive(flown)]);
        piece.cooldown(cooldown.clone()).radius(written::COMET_RADIUS.value).when(side);
    }
    Ok(())
}

pub fn phase_rush(r: &Reader, out: &mut Out) -> Read<()> {
    let trigger = Trigger::HealthDealt { share: r.v("DamageThreshold")?, window: r.v("Window")? };
    let lasts = Some(r.v("Duration")?);
    let speed = boost(BoostStat::MoveSpeed, r.calc("MoveSpeedCalc")?, lasts);
    let steady = grant(GearStat::SlowResist, r.num("SlowResist")?, lasts);
    out.piece(r.name, trigger, On::Owner, vec![speed, steady]).cooldown(r.calc("CooldownCalc")?);
    Ok(())
}

pub fn deathfire_touch(r: &Reader, out: &mut Out) -> Read<()> {
    let interval = 1.0 / r.v("TicksPerSecond")?;
    let lasts = Some(r.v("Duration")?);
    // The calculation is what a second of burning deals.
    let mut tick = r.hit(HitKind::Magic, "DamageCalc")?;
    tick.formula = scale(tick.formula, interval);
    let mut late = tick.clone();
    late.formula = scale(late.formula, r.v("DamageMultiplier")?);
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![every(tick, interval, lasts)]);
    // On top once it has burnt long enough, which a fight that keeps casting reaches.
    let after = r.v("TimeToAmp")?;
    let burning = Condition::InCombat(after);
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![every(late, interval, lasts)]).when(burning);
    out.review(format!("{}: the {after} s of burning are taken as that long in combat", r.name));
    out.unresolved(
        r.name,
        &format!(
            "abilities that hit an area burn for {} s and damage over time for {} s",
            r.v("AoEDuration")?,
            r.v("DotDuration")?
        ),
    );
    Ok(())
}
