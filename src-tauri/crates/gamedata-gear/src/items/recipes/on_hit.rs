//! What attacks carry: flat on-hit damage, stacking attack speed, every third attack.

use gamedata::gear::{Condition, Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, HitKind, Stat};

use crate::calc::{add, constant, mul};
use crate::make::*;
use crate::phrases::steps;
use crate::written;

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
    let every = written::SEETHING_EVERY.value.round() as u8;
    let again = vec![Effect::OnHitAgain { share: 1.0 }];
    out.piece(r.name, Trigger::NthAttack { every }, On::Target, again).when(Condition::FullStacks);
    out.review(format!("{}: the count starts once the stacks are full, one attack later than here", r.name));
    Ok(())
}

/// Light attacks deal physical damage and give armor penetration, dark ones the same of magic.
fn light_and_dark(r: &Reader, out: &mut Out) -> Read<()> {
    let turns = written::JUXTAPOSITION_EVERY.value;
    let half = |kind| -> Read<Effect> {
        let mut strike = hit(kind, r.num("OnHitDamage")?, "OnHitDamage");
        strike.count = 1.0 / turns;
        Ok(on_hit(strike))
    };
    // Every other attack is of each kind: half of both on every one of them.
    out.piece(r.name, Trigger::Attack, On::Target, vec![half(HitKind::Physical)?, half(HitKind::Magic)?]);
    let per_hit = r.calc("PenPerHit")?;
    let stacks = steps(r.v("PenMax")?, per_hit.value(1, 1, &|_| 0.0));
    let each =
        vec![grant(GearStat::ArmorPenPercent, per_hit.clone(), None), grant(GearStat::MagicPenPercent, per_hit, None)];
    let both = stacking(stacks, Some(r.v("BuffDuration")?), each, Vec::new());
    out.piece(r.name, Trigger::NthAttack { every: turns.round() as u8 }, On::Owner, vec![both]);
    out.review(format!("{}: each attack deals half of the light one's damage and half of the dark one's", r.name));
    Ok(())
}

/// Light attacks give resistances, dark ones penetration, in turns.
pub fn juxtaposition(r: &Reader, out: &mut Out) -> Read<()> {
    // Since 17.1, where what each hit adds is a calculation.
    if r.record.calc("PenPerHit").is_some() {
        return light_and_dark(r, out);
    }
    let seconds = r.v("BuffDuration")?;
    if r.v("DebuffDuration")? != seconds {
        return Err("light and dark no longer last as long as each other".to_string());
    }
    let per_hit = r.calc("ARMRPerHitScaling")?;
    let stacks = r.v("PenMax")? / r.v("PenPerHit")?;
    // One of each per pair of attacks, so one count serves both.
    let each = vec![
        boost(BoostStat::Armor, per_hit.clone(), None),
        boost(BoostStat::MagicResist, per_hit, None),
        grant(GearStat::ArmorPenPercent, r.num("PenPerHit")?, None),
        grant(GearStat::MagicPenPercent, r.num("PenPerHit")?, None),
    ];
    let both = stacking(stacks, Some(seconds), each, Vec::new());
    let turn = Trigger::NthAttack { every: written::JUXTAPOSITION_EVERY.value.round() as u8 };
    out.piece(r.name, turn, On::Owner, vec![both]);
    out.review(format!("{}: the light attacks come one before the dark ones", r.name));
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
    // Attacks alone count: abilities that hit do not.
    let trigger = Trigger::NthAttack { every: written::CLAWING_HITS.value.round() as u8 };
    let slowed = vec![slow(strength, r.v("MoveSpeedDuration")?)];
    out.piece(r.name, trigger, On::Target, slowed).cooldown(r.cooldown()?);
    let window = r.v("AttackCounterDuration")?;
    out.review(format!("{}: the attacks have to come within {window} s on one champion", r.name));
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
    let strike = on_hit(hit(HitKind::Physical, damage, "DamageAmount"));
    out.piece(r.name, every, On::Target, vec![strike, Effect::LifeStealApplies { share: 1.0 }]);
    Ok(())
}

pub fn winds_fury(r: &Reader, out: &mut Out) -> Read<()> {
    let mut damage = r.hit(HitKind::Physical, "BoltDamage")?;
    // "Affected by critical strike modifiers".
    damage.crit = true;
    let bolts = constant(r.effect(3)?);
    let effects = vec![on_hit(damage), Effect::OnHitBeside { share: 1.0 }];
    out.piece(r.name, Trigger::Attack, On::Splash, effects).targets = Some(bolts);
    Ok(())
}
