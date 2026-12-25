//! Domination's runes.

use gamedata::gear::{Condition, Effect, GearStat, Growth, GrowthEvent, On, Refund, Refunded, Source};
use gamedata::gear::{Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Charges, HitKind, Timing};

use crate::calc::{add, constant, scale};
use crate::make::*;
use crate::written;

pub fn electrocute(r: &Reader, out: &mut Out) -> Read<()> {
    let hits = written::ELECTROCUTE_HITS.value.round() as u8;
    let trigger = Trigger::NthHit { hits, window: Some(r.v("WindowDuration")?) };
    let bolt = Effect::Adaptive(r.hit(HitKind::Magic, "TotalDamage")?);
    out.piece(r.name, trigger, On::Target, vec![bolt]).cooldown(r.cooldown()?);
    Ok(())
}

pub fn dark_harvest(r: &Reader, out: &mut Out) -> Read<()> {
    let souls = counted(r.name, r.v("DamagePerSoulEssence")?);
    let mut reap = r.hit(HitKind::Magic, "TotalDamage")?;
    reap.formula = add(reap.formula, souls);
    let low = Condition::TargetBelow(r.v("HarvestThreshold")?);
    let cooldown = r.v("Cooldown")?;
    let trigger = Trigger::Damage;
    out.piece(r.name, trigger, On::Target, vec![Effect::Adaptive(reap)]).when(low).cooldown(constant(cooldown));
    // A takedown leaves only the reset time to wait.
    let back = constant(cooldown - r.v("CooldownResetValue")?);
    let reset = Refund { what: Refunded::Itself, seconds: Some(back), share: None };
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![Effect::Refund(reset)]);
    out.growth.push(Growth {
        name: r.name.to_string(),
        sources: vec![Source { event: GrowthEvent::ChampionHit, units: 1.0 }],
        charges: Some(Charges { max: 1, recharge: vec![cooldown] }),
        ..Growth::default()
    });
    Ok(())
}

pub fn hail_of_blades(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = r.split_num("ASBoost", "ASBoostRanged")?;
    // Gone once its attacks are spent; the duration is the longest wait between them.
    let hits = r.v("NumHits")?.round() as u8;
    let speed = vec![boost(BoostStat::AttackSpeed, haste, None)];
    let speed = for_attacks(hits, Some(r.v("Duration")?), speed);
    let cooldown = r.cooldown()?;
    out.piece(r.name, Trigger::Attack, On::Owner, vec![speed]).cooldown(cooldown.clone());
    let mut blade = r.hit(HitKind::True, "BonusDamage")?;
    blade.timing = Timing::PerAttack;
    blade.on_hit = true;
    blade.count = r.v("NumHits")?;
    out.piece(r.name, Trigger::Attack, On::Target, vec![damage(blade)]).cooldown(cooldown);
    let extra = r.v("MaxBonusHits")?;
    out.unresolved(r.name, &format!("each basic attack reset adds an attack to the count, up to {extra} more"));
    out.unresolved(r.name, "its attack speed goes past the attack speed cap, which nothing here lifts");
    out.review(format!("{}: the cooldown starts when the effect ends, later than counted here", r.name));
    Ok(())
}

pub fn cheap_shot(r: &Reader, out: &mut Out) -> Read<()> {
    let extra = damage(r.hit(HitKind::True, "DamageCalc")?);
    let piece = out.piece(r.name, Trigger::Damage, On::Target, vec![extra]);
    piece.when(Condition::TargetImpaired).cooldown(r.cooldown()?);
    Ok(())
}

pub fn taste_of_blood(r: &Reader, out: &mut Out) -> Read<()> {
    let heal = damage(r.hit(HitKind::Heal, "HealCalc")?);
    // It does not go off at full health, so it is not spent on nothing.
    let piece = out.piece(r.name, Trigger::Damage, On::Owner, vec![heal]);
    piece.cooldown(r.cooldown()?).when(Condition::OwnerBelow(1.0));
    Ok(())
}

pub fn sudden_impact(r: &Reader, out: &mut Out) -> Read<()> {
    let extra = damage(r.hit(HitKind::True, "BaseDamage")?);
    let armed = Condition::AfterDash(r.v("ArmedDuration")?);
    out.piece(r.name, Trigger::Damage, On::Target, vec![extra]).when(armed).cooldown(r.cooldown()?);
    Ok(())
}

pub fn sixth_sense(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Vision, r.name, Some(r.num("MeleeItemCalcValue")?));
    Ok(())
}

pub fn grisly_mementos(r: &Reader, out: &mut Out) -> Read<()> {
    let step = grant(GearStat::TrinketHaste, r.num("TrinketAH")?, None);
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![step],
        max: Some(r.v("MaxStacks")?),
        sources: vec![Source { event: GrowthEvent::Takedown, units: r.v("StacksPerTakedown")? }],
        ..Growth::default()
    });
    out.utility(UtilityKind::Vision, r.name, None);
    Ok(())
}

pub fn deep_ward(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Vision, r.name, Some(r.calc("DurationIncrease")?));
    Ok(())
}

// "Bounty Hunter": one stack per enemy champion taken down for the first time.
fn bounty(r: &Reader, per_unit: Vec<Effect>) -> Growth {
    Growth {
        name: r.name.to_string(),
        per_unit,
        max: Some(written::BOUNTIES.value),
        sources: vec![Source { event: GrowthEvent::Takedown, units: 1.0 }],
        ..Growth::default()
    }
}

pub fn treasure_hunter(r: &Reader, out: &mut Out) -> Read<()> {
    let extra = scale(counted(r.name, 1.0), r.v("GoldGrowth")?);
    out.utility(UtilityKind::Gold, r.name, Some(add(r.num("BaseGoldAmount")?, extra)));
    out.growth.push(bounty(r, Vec::new()));
    Ok(())
}

pub fn relentless_hunter(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = counted(r.name, r.v("OOCMS")?);
    out.utility(UtilityKind::OutOfCombatSpeed, r.name, Some(speed));
    out.growth.push(bounty(r, Vec::new()));
    Ok(())
}

pub fn ultimate_hunter(r: &Reader, out: &mut Out) -> Read<()> {
    let base = grant(GearStat::UltimateHaste, r.num("StartingUltAH")?, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![base]);
    let step = grant(GearStat::UltimateHaste, r.num("AdditionalUltAH")?, None);
    out.growth.push(bounty(r, vec![step]));
    Ok(())
}
