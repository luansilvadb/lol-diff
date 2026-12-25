//! Precision's keystones.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, HitKind, Timing};

use crate::calc::by_level;
use crate::make::*;

pub fn press_the_attack(r: &Reader, out: &mut Out) -> Read<()> {
    let hits = r.v("HitsRequired")?;
    let trigger = Trigger::NthHit { hits: hits.round() as u8, window: Some(r.v("TimeBetweenHits")?) };
    let burst = by_level(r.v("MinDamage")?, r.v("MaxDamage")?);
    let strike = vec![Effect::Adaptive(hit(HitKind::Magic, burst, "PressTheAttack"))];
    out.piece(r.name, trigger, On::Target, strike).cooldown(r.cooldown()?);
    // Held until a few seconds after leaving combat: the whole of a fight.
    let amp = amplify(r.num("BonusPercentDamage")?, DamageFilter::All, None, None);
    out.piece(r.name, trigger, On::Owner, vec![amp]);
    out.review(format!("{}: only basic attacks on one champion count, not abilities", r.name));
    Ok(())
}

pub fn lethal_tempo(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = boost(BoostStat::AttackSpeed, r.calc("ASPerStack")?, None);
    let gain = vec![stacking(r.v("MaxStacks")?, Some(r.v("Duration")?), vec![speed], Vec::new())];
    out.piece(r.name, Trigger::Attack, On::Owner, gain);
    let mut bolt = hit(HitKind::Magic, r.calc("NoteDamage")?, "NoteDamage");
    bolt.timing = Timing::PerAttack;
    out.piece(r.name, Trigger::Attack, On::Target, vec![Effect::Adaptive(bolt)]).when(Condition::FullStacks);
    Ok(())
}

pub fn fleet_footwork(r: &Reader, out: &mut Out) -> Read<()> {
    let heal = damage(r.hit(HitKind::Heal, "HealAmount")?);
    let speed = boost(BoostStat::MoveSpeed, r.calc("MoveSpeedCalc")?, Some(r.v("MSDuration")?));
    out.piece(r.name, Trigger::Energized, On::Owner, vec![heal, speed]);
    r.opt("MinionHealMod");
    Ok(())
}

pub fn conqueror(r: &Reader, out: &mut Out) -> Read<()> {
    let force = by_level(r.v("MinAdaptivePerStack")?, r.v("MaxAdaptivePerStack")?);
    let per_stack = vec![grant(GearStat::AdaptiveForce, force, None)];
    // Healing for a share of the damage dealt to champions is what omnivamp does.
    let share = r.split_num("HealingPercent", "RangedHealingPercent")?;
    let full = vec![grant(GearStat::Omnivamp, share, None)];
    let mut gain = stacking(r.v("MaxStacks")?, Some(r.v("BuffDuration")?), per_stack, full);
    if let Effect::Stacking(stacks) = &mut gain {
        stacks.per_trigger = if r.ranged { 1 } else { 2 };
    }
    out.piece(r.name, Trigger::Hit, On::Owner, vec![gain]);
    let apart = r.v("TimeUntilNextStackFromSameSpell")?;
    out.review(format!("{}: ability hits give a ranged owner 2 stacks, attacks 1", r.name));
    out.review(format!("{}: one cast only adds stacks again after {apart} s", r.name));
    Ok(())
}
