//! Damage taken less, reflected, and debuffs on whoever is near.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, On, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, HitKind, Scope, StateKind};

use crate::calc::constant;
use crate::make::*;

pub fn thorns(r: &Reader, out: &mut Out) -> Read<()> {
    let spikes = r.hit(HitKind::Magic, "TotalDamage")?;
    let cut = grievous(r.v("GrievousAmount")?, r.v("GrievousDuration")?);
    out.piece(r.name, Trigger::AttackTaken, On::Target, vec![damage(spikes), cut]);
    Ok(())
}

pub fn rock_solid(r: &Reader, out: &mut Out) -> Read<()> {
    let mut off = block(DamageFilter::Attacks, r.num("BlockBase")?, None, None);
    if let Effect::Mitigate(flat) = &mut off {
        flat.at_most = r.opt("WardenDamageMax");
    }
    out.piece(r.name, Trigger::Always, On::Owner, vec![off]);
    Ok(())
}

pub fn plating(r: &Reader, out: &mut Out) -> Read<()> {
    let share = if r.has("DamageReduction") { r.num("DamageReduction")? } else { constant(r.effect(1)?) };
    let less = mitigate(DamageFilter::Attacks, share, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![less]);
    Ok(())
}

pub fn resilience(r: &Reader, out: &mut Out) -> Read<()> {
    let less = mitigate(DamageFilter::Crits, r.num("PercentCritDamageReduction")?, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![less]);
    Ok(())
}

pub fn humility(r: &Reader, out: &mut Out) -> Read<()> {
    let chill = vec![slow(r.v("SlowAmount")?, r.v("SlowDuration")?)];
    let reach = r.v("Radius")?;
    out.piece(r.name, Trigger::Active, On::Around, chill).active().radius(reach).cooldown(r.cooldown()?);
    Ok(())
}

pub fn winters_caress(r: &Reader, out: &mut Out) -> Read<()> {
    let slowed = vec![boost(BoostStat::AttackSpeed, r.num("ASPDSlow")?, None)];
    out.piece(r.name, Trigger::Always, On::Around, slowed).radius(r.v("AuraRadius")?).one_at_a_time();
    Ok(())
}

pub fn voidborn_resilience(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.v("BonusResistPercentage")?;
    let more =
        vec![multiply(GearStat::Armor, Scope::Bonus, share), multiply(GearStat::MagicResist, Scope::Bonus, share)];
    let after = r.v("MaxStacks")?;
    out.piece(r.name, Trigger::Always, On::Owner, more).when(Condition::InCombat(after));
    Ok(())
}

pub fn steadfast(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BuffDuration")?;
    let full = vec![
        grant(GearStat::MagicResist, r.num("BonusMagicResist")?, Some(seconds)),
        boost(BoostStat::MoveSpeed, r.num("MoveSpeed")?, Some(seconds)),
    ];
    let max = r.v("MaxStacks")?;
    let apart = r.num("StackRefreshTimer")?;
    let gain = vec![stacking(max, Some(seconds), Vec::new(), full)];
    // One cast that keeps hitting adds a stack only so often; other casts are not held back.
    out.piece(r.name, Trigger::MagicDamageTaken, On::Owner, gain).per_cast = apart.value(1, 1, &|_| 0.0).into();
    out.review(format!("{}: damaging the champion also keeps the stacks up", r.name));
    let jump = Effect::Stacking(gamedata::gear::Stacking {
        max: max as u16,
        seconds: Some(seconds),
        per_trigger: r.v("ImmobilizeStacks")? as u8,
        per_stack: Vec::new(),
        at_max: Vec::new(),
    });
    out.piece(r.name, Trigger::Immobilized, On::Owner, vec![jump]);
    Ok(())
}

pub fn boundless_vitality(r: &Reader, out: &mut Out) -> Read<()> {
    let more = vec![grant(GearStat::HealingReceived, r.num("HealingIncrease")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, more);
    let shield = r.v("ShieldIncrease")?;
    if shield != r.v("HealingIncrease")? {
        return Err("shields and heals now grow by different shares".to_string());
    }
    Ok(())
}

pub fn magebane(r: &Reader, out: &mut Out) -> Read<()> {
    let barrier = shield(r.hit(HitKind::Shield, "ShieldCalc")?, DamageFilter::Magic, None);
    let calm = Trigger::OutOfCombat { seconds: r.v("OutOfCombatDuration")? };
    out.piece(r.name, calm, On::Owner, vec![barrier]);
    Ok(())
}

pub fn annul(r: &Reader, out: &mut Out) -> Read<()> {
    let veil = vec![Effect::State(gamedata::kit::State { kind: StateKind::SpellShield, seconds: None })];
    let piece = out.piece(r.name, Trigger::Always, On::Owner, veil);
    piece.cooldown(r.cooldown()?).restarts_on_damage = true;
    Ok(())
}

pub fn time_stop(r: &Reader, out: &mut Out) -> Read<()> {
    let still = vec![state(StateKind::Stasis, r.v("Duration")?)];
    let piece = out.piece(r.name, Trigger::Active, On::Owner, still);
    piece.active();
    if r.has("Cooldown") {
        piece.cooldown(r.cooldown()?);
    } else {
        out.review(format!("{}: a single use, without cooldown", r.name));
    }
    Ok(())
}

pub fn quicksilver(r: &Reader, out: &mut Out) -> Read<()> {
    // Mercurial Scimitar names the same active twice; its second heading does the work.
    if r.has("MoveSpeed") {
        return Ok(());
    }
    let free = vec![Effect::Cleanse { suppression: true, airborne: false }];
    out.piece(r.name, Trigger::Active, On::Owner, free).active().cooldown(r.cooldown()?);
    Ok(())
}

pub fn activate_quicksilver(r: &Reader, out: &mut Out) -> Read<()> {
    let free = Effect::Cleanse { suppression: true, airborne: false };
    let speed = boost(BoostStat::MoveSpeed, r.num("MoveSpeed")?, Some(r.v("MSDuration")?));
    out.piece("Quicksilver", Trigger::Active, On::Owner, vec![free, speed]).active().cooldown(r.cooldown()?);
    Ok(())
}

pub fn unsinkable(r: &Reader, out: &mut Out) -> Read<()> {
    // The stats already carry the slow resistance.
    r.v("SlowResistTooltip")?;
    out.utility(UtilityKind::Mobility, r.name, None);
    Ok(())
}
