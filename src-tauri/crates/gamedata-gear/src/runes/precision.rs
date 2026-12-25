//! Precision's keystones.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, On, Trigger};
use gamedata::kit::{BoostStat, HitKind, Timing};

use crate::calc::by_level;
use crate::make::*;
use crate::written;

pub fn press_the_attack(r: &Reader, out: &mut Out) -> Read<()> {
    // Only basic attacks count, so abilities between them neither add to it nor hold it back.
    let trigger = Trigger::NthAttack { every: r.v("HitsRequired")?.round() as u8 };
    let burst = by_level(r.v("MinDamage")?, r.v("MaxDamage")?);
    let strike = vec![Effect::Adaptive(hit(HitKind::Magic, burst, "PressTheAttack"))];
    out.piece(r.name, trigger, On::Target, strike).cooldown(r.cooldown()?);
    // Held until a few seconds after leaving combat: the whole of a fight.
    let amp = amplify(r.num("BonusPercentDamage")?, DamageFilter::All, None, None);
    out.piece(r.name, trigger, On::Owner, vec![amp]);
    let apart = r.v("TimeBetweenHits")?;
    out.review(format!("{}: the attacks have to land on one champion, {apart} s apart at most", r.name));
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
    Ok(())
}

pub fn conqueror(r: &Reader, out: &mut Out) -> Read<()> {
    let force = by_level(r.v("MinAdaptivePerStack")?, r.v("MaxAdaptivePerStack")?);
    let per_stack = vec![grant(GearStat::AdaptiveForce, force, None)];
    // Healing for a share of the damage dealt to champions is what omnivamp does.
    let share = r.split_num("HealingPercent", "RangedHealingPercent")?;
    let full = vec![grant(GearStat::Omnivamp, share, None)];
    let gain = stacking(r.v("MaxStacks")?, Some(r.v("BuffDuration")?), per_stack, full);
    let adding = |stacks: f64| {
        let mut gain = gain.clone();
        if let Effect::Stacking(stacking) = &mut gain {
            stacking.per_trigger = stacks.round() as u8;
        }
        vec![gain]
    };
    // A ranged owner's attacks add fewer than their abilities do.
    let ranged = written::CONQUEROR_RANGED_ATTACK.value;
    let from_attack = if r.ranged { ranged } else { written::CONQUEROR_STACKS.value };
    out.piece(r.name, Trigger::Attack, On::Owner, adding(from_attack));
    let cast = out.piece(r.name, Trigger::AbilityHit, On::Owner, adding(written::CONQUEROR_STACKS.value));
    cast.per_cast = Some(r.v("TimeUntilNextStackFromSameSpell")?);
    Ok(())
}
