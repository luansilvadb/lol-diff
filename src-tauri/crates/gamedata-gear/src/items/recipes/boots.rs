//! The effects of boots and of their upgrades.

use gamedata::gear::{Condition, DamageFilter, GearStat, Growth, GrowthEvent, On, Source, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, HitKind};

use crate::make::*;
use crate::phrases::{per_takedown, said};
use crate::written;

pub fn ionian_insight(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::SummonerHaste, r.num("SummonerHaste")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    Ok(())
}

pub fn noxian_haste(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = boost(BoostStat::MoveSpeed, r.calc("MSAmount")?, Some(r.v("Duration")?));
    for trigger in [Trigger::AbilityHit, Trigger::Support, Trigger::SummonerCast] {
        out.piece(r.name, trigger, On::Owner, vec![speed.clone()]);
    }
    Ok(())
}

/// The slow resistance is already among the stats.
pub fn slow_resist(r: &Reader, out: &mut Out) -> Read<()> {
    r.v("SlowResistTooltip")?;
    out.utility(UtilityKind::Mobility, r.name, None);
    Ok(())
}

pub fn noxian_fervor(r: &Reader, out: &mut Out) -> Read<()> {
    let force = r.calc("MSToAdaptiveCalc")?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::AdaptiveForce, force)]);
    Ok(())
}

/// Takedowns kept for the whole match, so it grows with the match and not within a fight.
pub fn slay(r: &Reader, out: &mut Out) -> Read<()> {
    // Since 17.1 the text gives the most it comes to, not how many times it counts.
    if !r.has("MaxStacks") {
        return said(per_takedown(r, out)?);
    }
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::Omnivamp, r.num("OmnivampOnTakedown")?, None)],
        max: Some(r.v("MaxStacks")?),
        sources: vec![Source { event: GrowthEvent::Takedown, units: 1.0 }],
        ..Default::default()
    });
    Ok(())
}

pub fn now_and_forever(r: &Reader, out: &mut Out) -> Read<()> {
    let half = written::HALF_HEALTH.value;
    let damage = vec![amplify(r.num("DamageMod")?, DamageFilter::All, None, None)];
    out.piece(r.name, Trigger::Always, On::Owner, damage).when(Condition::OwnerAbove(half));
    // What the owner receives: counting it as power too would raise its own heals twice.
    let healing = vec![grant(GearStat::HealingReceived, r.num("HealingMod")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, healing).when(Condition::OwnerBelow(half));
    Ok(())
}

/// Shields against one kind of damage after taking it from a champion.
fn noxian_shield(r: &Reader, out: &mut Out, trigger: Trigger, of: DamageFilter) -> Read<()> {
    let value = hit(HitKind::Shield, r.calc("ShieldAmountCalc")?, "ShieldAmountCalc");
    let effects = vec![shield(value, of, Some(r.v("ShieldDuration")?))];
    out.piece(r.name, trigger, On::Owner, effects).cooldown(r.cooldown()?);
    Ok(())
}

pub fn noxian_endurance(r: &Reader, out: &mut Out) -> Read<()> {
    noxian_shield(r, out, Trigger::PhysicalDamageTaken, DamageFilter::Physical)
}

pub fn noxian_persistence(r: &Reader, out: &mut Out) -> Read<()> {
    noxian_shield(r, out, Trigger::MagicDamageTaken, DamageFilter::Magic)
}

/// Gunmetal Greaves still hold a speed on attack that no text mentions: it is noted, not counted.
pub fn gunmetal(r: &Reader, out: &mut Out) -> Read<()> {
    r.calc("MSAmount")?;
    out.review(format!("{}: the record holds a speed on attack that neither text nor wiki mentions", r.name));
    Ok(())
}
