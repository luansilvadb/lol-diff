//! What attacks carry: flat on-hit damage, stacking attack speed, every third attack.

use gamedata::gear::{Condition, Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, HitKind, Stat};

use crate::calc::{add, constant, mul};
use crate::make::*;

fn simple(r: &Reader, out: &mut Out, kind: HitKind, value: &str) -> Read<()> {
    let hit = r.hit(kind, value)?;
    out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(hit)]);
    Ok(())
}

fn flat(r: &Reader, out: &mut Out, kind: HitKind, value: &str) -> Read<()> {
    let hit = hit(kind, r.num(value)?, value);
    out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(hit)]);
    Ok(())
}

pub fn sting(r: &Reader, out: &mut Out) -> Read<()> {
    flat(r, out, HitKind::Physical, "OnHitDamage")
}

pub fn icathian_bite(r: &Reader, out: &mut Out) -> Read<()> {
    simple(r, out, HitKind::Magic, "TotalOnHitDamage")
}

pub fn fray(r: &Reader, out: &mut Out) -> Read<()> {
    simple(r, out, HitKind::Magic, "OnHitDamage")
}

pub fn wrath(r: &Reader, out: &mut Out) -> Read<()> {
    flat(r, out, HitKind::Magic, "OnHitDamage")
}

pub fn seething_strike(r: &Reader, out: &mut Out) -> Read<()> {
    let gain = vec![boost(BoostStat::AttackSpeed, r.num("AttackSpeedPerStack")?, None)];
    let stacks = stacking(r.v("MaxStacks")?, Some(r.v("BuffDuration")?), gain, Vec::new());
    out.piece(r.name, Trigger::Attack, On::Owner, vec![stacks]);
    if !r.text.contains("every third") {
        return Err("the text no longer says every third attack".to_string());
    }
    let again = vec![Effect::OnHitAgain { share: 1.0 }];
    out.piece(r.name, Trigger::NthAttack { every: 3 }, On::Target, again).when(Condition::FullStacks);
    Ok(())
}

/// Light attacks give resistances, dark ones penetration, in turns.
pub fn juxtaposition(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BuffDuration")?;
    let per_hit = r.calc("ARMRPerHitScaling")?;
    r.calc("ARMRMaxScaling")?;
    let stacks = r.v("PenMax")? / r.v("PenPerHit")?;
    let resists = vec![boost(BoostStat::Armor, per_hit.clone(), None), boost(BoostStat::MagicResist, per_hit, None)];
    let light = stacking(stacks, Some(seconds), resists, Vec::new());
    out.piece(r.name, Trigger::NthAttack { every: 2 }, On::Owner, vec![light]);
    let pen = vec![
        grant(GearStat::ArmorPenPercent, r.num("PenPerHit")?, None),
        grant(GearStat::MagicPenPercent, r.num("PenPerHit")?, None),
    ];
    let dark = stacking(stacks, Some(r.v("DebuffDuration")?), pen, Vec::new());
    out.piece(r.name, Trigger::NthAttack { every: 2 }, On::Owner, vec![dark]);
    Ok(())
}

pub fn mists_edge(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.split("MeleeValue", "RangedValue")?;
    let damage = hit(HitKind::Physical, r.of_target(Stat::CurrentHealth, share), "MeleeValue");
    out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(damage)]);
    Ok(())
}

pub fn clawing_shadows(r: &Reader, out: &mut Out) -> Read<()> {
    // The text shows one figure for every owner, though the record still holds a ranged one.
    let strength = -r.v("MoveSpeedMod")?;
    r.opt("RangedMoveSpeedMod");
    let trigger = Trigger::NthHit { hits: 3, window: Some(r.v("AttackCounterDuration")?) };
    let slowed = vec![slow(strength, r.v("MoveSpeedDuration")?)];
    out.piece(r.name, trigger, On::Target, slowed).cooldown(r.cooldown()?);
    Ok(())
}

pub fn rage(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = boost(BoostStat::FlatMoveSpeed, r.calc("MSBonusSplit")?, Some(r.v("MoveSpeedDuration")?));
    out.piece(r.name, Trigger::Attack, On::Owner, vec![speed]);
    Ok(())
}

/// Every third attack, up to more on a target missing health.
pub fn bring_it_down(r: &Reader, out: &mut Out) -> Read<()> {
    let base = r.calc("DamageAmount")?;
    let extra = r.v("MaxAmpNumber")? - 1.0;
    r.calc("MaximumDamage")?;
    let missing = r.of_target(Stat::MissingHealthFraction, extra);
    let damage = add(base.clone(), mul(base, missing));
    let every = Trigger::NthAttack { every: r.v("AttackCount")?.round() as u8 };
    out.piece(r.name, every, On::Target, vec![on_hit(hit(HitKind::Physical, damage, "DamageAmount"))]);
    Ok(())
}

pub fn winds_fury(r: &Reader, out: &mut Out) -> Read<()> {
    let mut damage = r.hit(HitKind::Physical, "BoltDamage")?;
    // "Affected by critical strike modifiers".
    damage.crit = true;
    let bolts = constant(r.effect(3)?);
    out.piece(r.name, Trigger::Attack, On::Splash, vec![on_hit(damage)]).targets = Some(bolts);
    Ok(())
}
