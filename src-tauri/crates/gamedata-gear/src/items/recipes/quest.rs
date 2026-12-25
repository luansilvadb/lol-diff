//! The support quest and what its finished items do.

use gamedata::gear::{DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Source, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Charges, HitKind, Stat, Timing};

use crate::calc::{add, constant};
use crate::make::*;
use crate::written;

pub fn support_quest(r: &Reader, out: &mut Out) -> Read<()> {
    let needed = r.v("QuestGoldRequirement")?;
    let per_charge = r.split("GoldOnHitMelee", "GoldOnHit")?;
    let (stored, recharge) = (r.v("MaxCharges")?, r.v("ChargeCooldown")?);
    // The item's own income counts too.
    let per_second = per_charge / recharge + r.v("GP10")? / 10.0;
    out.growth.push(Growth {
        name: r.name.to_string(),
        max: Some(needed),
        sources: vec![
            Source { event: GrowthEvent::ChampionHit, units: per_charge },
            Source { event: GrowthEvent::MinionKill, units: per_charge },
        ],
        charges: Some(Charges { max: stored.round() as u8, recharge: vec![recharge] }),
        seconds_to_max: Some((needed - stored * per_charge).max(0.0) / per_second),
        ..Default::default()
    });
    out.utility(UtilityKind::Gold, r.name, Some(constant(per_charge)));
    Ok(())
}

/// The gold is counted with the quest above.
pub fn shared_riches(_: &Reader, _: &mut Out) -> Read<()> {
    Ok(())
}

pub fn upgrade(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Other, r.name, None);
    Ok(())
}

pub fn blessing_of_the_mountain(r: &Reader, out: &mut Out) -> Read<()> {
    let less = r.split_num("MeleeShieldDRPercentage", "RangedShieldDRPercentage")?;
    let linger = r.v("ShieldLingerAfterInitiallyPopped")?;
    let guard = vec![mitigate(DamageFilter::All, less, Some(linger))];
    let cooldown = r.cooldown()?;
    // Each hit from a champion starts the cooldown over, and the slow lands as the guard ends.
    out.piece(r.name, Trigger::DamageTaken, On::Owner, guard).cooldown(cooldown.clone()).restarts_on_damage = true;
    let chill = vec![delayed(linger, vec![slow(r.v("SlowAmount")?, r.v("SlowDuration")?)])];
    let reach = r.v("Radius")?;
    let wave = out.piece(r.name, Trigger::DamageTaken, On::Around, chill);
    wave.radius(reach).cooldown(cooldown).restarts_on_damage = true;
    Ok(())
}

pub fn dream_maker(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("BubbleDuration")?;
    let mut bubble = hit(HitKind::Magic, r.calc("ProcDmg")?, "ProcDmg");
    bubble.timing = Timing::NextAttack;
    let guard = block(DamageFilter::All, r.calc("FlatDR")?, Some(seconds), Some(1));
    let dream = Effect::Lasting { seconds, effects: vec![damage(bubble)] };
    out.piece(r.name, Trigger::Support, On::Ally, vec![dream, guard]).cooldown(r.cooldown()?);
    out.review(format!("{}: an ability spends the damage bubble as an attack does", r.name));
    Ok(())
}

pub fn void_explosion(r: &Reader, out: &mut Out) -> Read<()> {
    let flat = r.calc("TooltipDamage")?;
    let share = r.of_target(Stat::Health, r.v("PercentHPDamage")?);
    let blast = damage(hit(HitKind::Magic, add(flat, share), "TooltipDamage"));
    let late = delayed(written::EXPLOSION_DELAY.value, vec![blast]);
    out.piece(r.name, Trigger::AbilityHit, On::Area, vec![late]).cooldown(r.calc("Cooldown")?);
    Ok(())
}

pub fn going_sledding(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = r.num("MoveSpeedBuff")?;
    let lasts = Some(r.v("BuffDuration")?);
    let run = wearing_off(ally_boost(BoostStat::MoveSpeed, speed, lasts));
    // Bonus health that runs out, though the game's text calls it restoring.
    let sturdier = grant(GearStat::Health, r.calc("BonusHealthBuff")?, lasts);
    let reach = r.v("MoveSpeedRange")?;
    let cooldown = r.cooldown()?;
    out.piece(r.name, Trigger::Impair, On::OwnerAndAlly, vec![sturdier, run]).radius(reach).cooldown(cooldown);
    out.review(format!("{}: the move speed runs down over its duration", r.name));
    Ok(())
}
