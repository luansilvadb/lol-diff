//! The effects of boots and of their upgrades.

use gamedata::gear::{Condition, DamageFilter, GearStat, On, Trigger, UtilityKind};
use gamedata::kit::{BoostStat, HitKind};

use crate::make::*;

pub fn ionian_insight(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = vec![grant(GearStat::SummonerHaste, r.num("SummonerHaste")?, None)];
    out.piece(r.name, Trigger::Always, On::Owner, haste);
    r.opt("FeatsHaste");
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
pub fn fleetfooted(r: &Reader, out: &mut Out) -> Read<()> {
    r.v("SlowResistTooltip")?;
    out.utility(UtilityKind::Mobility, r.name, None);
    r.opt("FeatsMS");
    Ok(())
}

pub fn noxian_fervor(r: &Reader, out: &mut Out) -> Read<()> {
    let force = r.calc("MSToAdaptiveCalc")?;
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::AdaptiveForce, force)]);
    Ok(())
}

pub fn slay(r: &Reader, out: &mut Out) -> Read<()> {
    let drain = vec![grant(GearStat::Omnivamp, r.num("OmnivampOnTakedown")?, None)];
    let stacks = stacking(r.v("MaxStacks")?, None, drain, Vec::new());
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![stacks]);
    Ok(())
}

pub fn now_and_forever(r: &Reader, out: &mut Out) -> Read<()> {
    let damage = vec![amplify(r.num("DamageMod")?, DamageFilter::All, None, None)];
    out.piece(r.name, Trigger::Always, On::Owner, damage).when(Condition::OwnerAbove(0.5));
    let share = r.num("HealingMod")?;
    let healing =
        vec![grant(GearStat::HealingReceived, share.clone(), None), grant(GearStat::HealShieldPower, share, None)];
    out.piece(r.name, Trigger::Always, On::Owner, healing).when(Condition::OwnerBelow(0.5));
    Ok(())
}

/// Shields against one kind of damage after taking it from a champion.
fn noxian_shield(r: &Reader, out: &mut Out, trigger: Trigger, of: DamageFilter) -> Read<()> {
    let value = hit(HitKind::Shield, r.calc("ShieldAmountCalc")?, "ShieldAmountCalc");
    let effects = vec![shield(value, of, Some(r.v("ShieldDuration")?))];
    out.piece(r.name, trigger, On::Owner, effects).cooldown(r.cooldown()?);
    r.opt("ShieldAmount");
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
    r.opt("Duration");
    out.review(format!("{}: the record holds a speed on attack that neither text nor wiki mentions", r.name));
    Ok(())
}
