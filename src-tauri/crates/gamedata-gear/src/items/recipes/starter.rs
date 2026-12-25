//! Doran's items, Cull, the Glory items and the guardian items.

use gamedata::gear::{Condition, DamageFilter, GearStat, Growth, GrowthEvent, On, Source, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, HitKind};

use crate::calc::constant;
use crate::make::*;

pub fn helping_hand(r: &Reader, out: &mut Out) -> Read<()> {
    let name = ["BonusDamage", "BonusMinionDamage", "BonusDamageToMinions"].into_iter().find(|n| r.has(n));
    let amount = r.num(name.ok_or("no bonus damage against minions in the record")?)?;
    out.utility(UtilityKind::Waveclear, r.name, Some(amount));
    Ok(())
}

pub fn drain(r: &Reader, out: &mut Out) -> Read<()> {
    let base = r.v("ManaRestorePerSecond")?;
    let fighting = r.v("ManaRestorePerSecondUpgraded")?;
    let seconds = r.v("UpgradeDuration")?;
    let plain = vec![grant(GearStat::ManaPerSecond, constant(base), None)];
    out.piece(r.name, Trigger::Always, On::Owner, plain);
    let more = vec![grant(GearStat::ManaPerSecond, constant(fighting - base), Some(seconds))];
    out.piece(r.name, Trigger::Damage, On::Owner, more);
    out.utility(UtilityKind::LaneSustain, r.name, Some(constant(base)));
    let healed = r.v("ManaToHealthConversion")?;
    out.review(format!("{}: champions without mana are healed for {healed} of it instead", r.name));
    r.opt("HealthRestorePerSecond");
    Ok(())
}

pub fn enduring_focus(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("RegenDuration")?;
    let total = r.split_num("MaxRegenAmount", "MaxRangeRegenAmount")?;
    let regen = over(hit(HitKind::Heal, total.clone(), "MaxRegenAmount"), seconds);
    out.piece(r.name, Trigger::DamageTaken, On::Owner, vec![regen]);
    out.utility(UtilityKind::LaneSustain, r.name, Some(total));
    r.opt("RangeRegenMult");
    // "Up to": the full figure comes from taking the most damage.
    out.review(format!("{}: the regeneration is the most it can give", r.name));
    Ok(())
}

pub fn reap(r: &Reader, out: &mut Out) -> Read<()> {
    let heal = hit(HitKind::Heal, r.num("OnHitHeal")?, "OnHitHeal");
    out.piece(r.name, Trigger::Attack, On::Owner, vec![on_hit(heal)]);
    let gold = r.v("MinionKillGold")? * r.v("MinionKillThreshold")? + r.v("CompleteGold")?;
    out.utility(UtilityKind::Gold, r.name, Some(constant(gold)));
    Ok(())
}

pub fn glory(r: &Reader, out: &mut Out) -> Read<()> {
    let max = r.v("MaxGloryStacks")?;
    let growth = Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::AbilityPower, r.num("APPerGlory")?, None)],
        max: Some(max),
        sources: vec![
            Source { event: GrowthEvent::Kill, units: r.v("GloryOnKill")? },
            Source { event: GrowthEvent::Assist, units: r.v("GloryOnAssist")? },
        ],
        lost_on_death: Some(r.v("GloryLossOnDeath")?),
        ..Default::default()
    };
    if r.has("MoveSpeedMod") {
        let speed = vec![boost(BoostStat::MoveSpeed, r.num("MoveSpeedMod")?, None)];
        let from = r.v("GloryThreshold")?;
        out.piece(r.name, Trigger::Always, On::Owner, speed).when(Condition::AtLeast(from));
    }
    out.growth.push(growth);
    Ok(())
}

/// Doran's Bow has no text for what it gives: health on every hit.
pub fn health_on_hit(r: &Reader, out: &mut Out) -> Read<()> {
    let heal = hit(HitKind::Heal, r.num("HealthOnHit")?, "HealthOnHit");
    out.piece(r.name, Trigger::Attack, On::Owner, vec![on_hit(heal)]);
    Ok(())
}

/// The guardian items' regeneration is among their stats; only the fallback for champions without
/// mana is a figure of its own.
pub fn recovery(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::LaneSustain, r.name, None);
    if r.text.contains("Mana") {
        let healed = r.effect(1)?;
        out.review(format!("{}: champions without mana are healed {healed} a second instead", r.name));
    }
    Ok(())
}

pub fn undaunted(r: &Reader, out: &mut Out) -> Read<()> {
    let against_dot = block(DamageFilter::All, constant(r.effect(1)?), None, None);
    let over_time = r.effect(2)?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![against_dot]);
    out.review(format!("{}: damage over time is only blocked for {over_time} of the figure", r.name));
    Ok(())
}
