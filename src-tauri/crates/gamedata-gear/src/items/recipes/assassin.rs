//! Takedown rewards, ambushes, lethality actives and execution.

use gamedata::gear::{Condition, Effect, GearStat, Growth, GrowthEvent, On, Refunded, Source, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Control, ControlKind, HitKind, Timing};

use crate::calc::{add, constant, mul, scale};
use crate::make::*;

pub fn death(r: &Reader, out: &mut Out) -> Read<()> {
    let kill = vec![Effect::Execute { below: r.num("ExecuteThreshold")? }];
    out.piece(r.name, Trigger::Damage, On::Target, kill);
    Ok(())
}

pub fn taxes(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Gold, r.name, Some(r.num("GoldAmount")?));
    Ok(())
}

pub fn flux(r: &Reader, out: &mut Out) -> Read<()> {
    // The calculation is in percent points.
    let share = scale(r.calc("UltimateRefund")?, 0.01);
    // A share of the whole cooldown, not of what is left of it.
    let back = Effect::RefundTotal { what: Refunded::Ultimate, share };
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![back]);
    Ok(())
}

/// Attack damage after a champion dies, more for each one killed before.
pub fn eminence(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BuffDuration")?;
    // All of it is the takedown's buff: the champions counted only make it bigger.
    let kills = counted(r.name, 1.0);
    let damage = add(r.calc("BaseADBonus")?, mul(r.calc("{619bce2f}")?, kills));
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![grant(GearStat::AttackDamage, damage, Some(seconds))]);
    out.growth.push(Growth {
        name: r.name.to_string(),
        sources: vec![Source { event: GrowthEvent::Takedown, units: 1.0 }],
        ..Default::default()
    });
    Ok(())
}

pub fn shaped_charge(r: &Reader, out: &mut Out) -> Read<()> {
    let charge = r.hit(HitKind::True, "AbilityDamageCalc")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![damage(charge)]).cooldown(r.cooldown()?);
    Ok(())
}

pub fn sabotage(r: &Reader, out: &mut Out) -> Read<()> {
    let mut blow = r.hit(HitKind::True, "DamageCalc")?;
    blow.timing = Timing::Over(r.num("DoTDuration")?);
    out.utility(UtilityKind::Structures, r.name, Some(blow.formula));
    Ok(())
}

pub fn nightstalker(r: &Reader, out: &mut Out) -> Read<()> {
    let strike = r.hit(HitKind::True, "ProcDamage")?;
    let unseen = r.v("OutOfVisionDuration")?;
    out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(strike)]).when(Condition::Unseen(unseen));
    let ready = r.v("AttackReadyDuration")?;
    out.review(format!("{}: the attack stays ready {ready} s after the owner is seen", r.name));
    Ok(())
}

pub fn blackout(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Vision, r.name, Some(constant(r.effect(2)?)));
    r.calc("TotalWardDamage")?;
    Ok(())
}

pub fn haunt(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::OutOfCombatSpeed, r.name, Some(r.calc("OOCMS")?));
    Ok(())
}

pub fn wraith_step(r: &Reader, out: &mut Out) -> Read<()> {
    // The values are percent points.
    let speed = r.split("MeleeItemCalcValueB", "RangedItemCalcValueB")? / 100.0;
    let seconds = r.calc("Duration")?;
    let run = boost(BoostStat::MoveSpeed, constant(speed), None);
    let mut run = vec![run];
    if let Some(Effect::Boost(boost)) = run.first_mut() {
        boost.duration = Some(seconds);
    }
    out.piece(r.name, Trigger::Active, On::Owner, run).active().cooldown(r.cooldown()?);
    Ok(())
}

pub fn famine(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = r.split_calc("HasteFromADMelee", "HasteFromADRanged")?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![grant(GearStat::AbilityHaste, haste, None)]);
    Ok(())
}

pub fn feast(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("OmnivampDuration")?;
    let drain = vec![grant(GearStat::Omnivamp, r.num("OmnivampOnTakedown")?, Some(seconds))];
    out.piece(r.name, Trigger::Takedown, On::Owner, drain);
    Ok(())
}

/// Wraiths that chase whoever is near, slowing the longer the farther they had to go.
pub fn wraithcaller(r: &Reader, out: &mut Out) -> Read<()> {
    let least = r.v("SpookyGhostDebuffDurationMin")?;
    let slowed = Effect::Control(Control {
        kind: ControlKind::Slow,
        duration: constant(least),
        longest: Some(r.num("SpookyGhostDebuffDurationMax")?),
        strength: Some(r.num("SpookyGhostSlowAmount")?),
        conditional: false,
    });
    // As far as they get before they fade.
    let reach = r.v("SpookyGhostMSBase")? * r.v("SpookyGhostLifetime")?;
    let count = r.num("SpookyGhostCountBase")?;
    let hunt = out.piece(r.name, Trigger::Active, On::Area, vec![slowed]);
    hunt.active().range(reach).cooldown(r.cooldown()?).targets = Some(count);
    out.review(format!("{}: slows for the {least} s of the shortest chase", r.name));
    Ok(())
}

pub fn accursed_demise(r: &Reader, out: &mut Out) -> Read<()> {
    // Faster wraiths, and one more of them after the whole team: nothing a fight shows.
    out.utility(UtilityKind::Other, r.name, Some(r.num("TakedownSpookyGhostMS")?));
    Ok(())
}
