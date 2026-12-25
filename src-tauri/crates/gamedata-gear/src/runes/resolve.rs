//! Resolve's keystones.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Source, Trigger};
use gamedata::kit::{Charges, HitKind};

use crate::calc::by_level;
use crate::make::*;

pub fn grasp(r: &Reader, out: &mut Out) -> Read<()> {
    let every = r.v("TriggerTime")?;
    let cooldown = crate::calc::constant(every);
    let in_combat = Condition::InCombat(every);
    let burn = damage(r.hit(HitKind::Magic, "DamageCalc")?);
    out.piece(r.name, Trigger::Attack, On::Target, vec![burn]).when(in_combat).cooldown(cooldown.clone());
    let heal = damage(r.hit(HitKind::Heal, "HealCalc")?);
    out.piece(r.name, Trigger::Attack, On::Owner, vec![heal]).when(in_combat).cooldown(cooldown);
    let health = r.split_num("MaxHealthPerProc", "RangedHealthPerProc")?;
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::Health, health, None)],
        sources: vec![Source { event: GrowthEvent::ChampionHit, units: 1.0 }],
        charges: Some(Charges { max: 1, recharge: vec![every] }),
        ..Growth::default()
    });
    r.opt("MeleeFlatHeal");
    Ok(())
}

pub fn aftershock(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = r.v("DelayBeforeBurst")?;
    let cap = r.calc("MaxResistCalc")?;
    let armor = capped(GearStat::Armor, r.calc("ArmorBuff")?, cap.clone(), Some(lasts));
    let resist = capped(GearStat::MagicResist, r.calc("MagicResistBuff")?, cap, Some(lasts));
    let cooldown = r.cooldown()?;
    out.piece(r.name, Trigger::Immobilize, On::Owner, vec![armor, resist]).cooldown(cooldown.clone());
    let burst = damage(r.hit(HitKind::Magic, "DamageCalc")?);
    let area = out.piece(r.name, Trigger::Immobilize, On::Around, vec![burst]);
    area.cooldown(cooldown).radius(r.v("DamageRadius")?);
    out.review(format!("{}: the burst lands {lasts} s after immobilizing", r.name));
    Ok(())
}

pub fn guardian(r: &Reader, out: &mut Out) -> Read<()> {
    let shield = r.hit(HitKind::Shield, "ShieldCalc")?;
    let guard: Effect = crate::make::shield(shield, DamageFilter::All, Some(r.v("ShieldDuration")?));
    let cooldown = r.calc("CooldownCalc")?;
    let piece = out.piece(r.name, Trigger::DamageTaken, On::OwnerAndAlly, vec![guard]);
    piece.cooldown(cooldown).radius(r.v("SnuggleRange")?);
    let threshold = by_level(r.v("ThresholdMin")?, r.v("ThresholdMax")?);
    out.review(format!(
        "{}: only once {:.0} to {:.0} damage lands within {} s",
        r.name,
        threshold.value(1, 1, &|_| 0.0),
        threshold.value(1, 18, &|_| 0.0),
        r.v("GuardDuration")?
    ));
    r.opt("ThresholdCalc");
    Ok(())
}
