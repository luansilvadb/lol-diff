//! Resolve's keystones.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Source, Trigger};
use gamedata::kit::{Charges, HitKind};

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
    Ok(())
}

pub fn aftershock(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = r.v("DelayBeforeBurst")?;
    let cap = r.calc("MaxResistCalc")?;
    let armor = capped(GearStat::Armor, r.calc("ArmorBuff")?, cap.clone(), Some(lasts));
    let resist = capped(GearStat::MagicResist, r.calc("MagicResistBuff")?, cap, Some(lasts));
    let cooldown = r.cooldown()?;
    out.piece(r.name, Trigger::Immobilize, On::Owner, vec![armor, resist]).cooldown(cooldown.clone());
    let burst = delayed(lasts, vec![damage(r.hit(HitKind::Magic, "DamageCalc")?)]);
    let area = out.piece(r.name, Trigger::Immobilize, On::Around, vec![burst]);
    area.cooldown(cooldown).radius(r.v("DamageRadius")?);
    Ok(())
}

pub fn guardian(r: &Reader, out: &mut Out) -> Read<()> {
    let shield = r.hit(HitKind::Shield, "ShieldCalc")?;
    let guard: Effect = crate::make::shield(shield, DamageFilter::All, Some(r.v("ShieldDuration")?));
    let cooldown = r.calc("CooldownCalc")?;
    // Everyone this near is guarded, and the shield is for "both of you": the owner and the one hurt.
    let near = r.v("SnuggleRange")?;
    // A lethal blow sets it off however small it is.
    let last = out.piece(r.name, Trigger::Lethal, On::OwnerAndAlly, vec![guard.clone()]);
    last.cooldown(cooldown.clone()).radius(near).with_ally();
    let piece = out.piece(r.name, Trigger::DamageTaken, On::OwnerAndAlly, vec![guard]);
    piece.cooldown(cooldown).radius(near).with_ally();
    let enough = Condition::DamageWithin {
        first: r.v("ThresholdMin")?,
        last: r.v("ThresholdMax")?,
        window: r.v("GuardDuration")?,
    };
    piece.when(enough);
    out.unresolved(r.name, "damage taken by the guarded ally sets it off too, which no trigger tells");
    out.unresolved(r.name, "an ability cast on an ally guards it from farther away, which no word tells");
    Ok(())
}
