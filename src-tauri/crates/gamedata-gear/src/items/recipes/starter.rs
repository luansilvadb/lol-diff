//! Doran's items, Cull, the Glory items and the guardian items.

use gamedata::gear::UtilityKind;
use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Source, Trigger};
use gamedata::kit::{BoostStat, HitKind, Scope, Stat};

use crate::calc::{clamp, constant, mul};
use crate::make::*;
use crate::written;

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
    // Without mana to restore, part of it is health instead.
    let share = r.v("ManaToHealthConversion")?;
    let health = |amount, seconds| vec![grant(GearStat::HealthPerSecond, constant(amount * share), seconds)];
    out.piece(r.name, Trigger::Always, On::Owner, health(base, None)).when(Condition::Manaless);
    let more = health(fighting - base, Some(seconds));
    out.piece(r.name, Trigger::Damage, On::Owner, more).when(Condition::Manaless);
    Ok(())
}

pub fn enduring_focus(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("RegenDuration")?;
    // One calculation for both kinds of owner since 17.1, a pair of values before.
    let total = match r.calc("TooltipRegenAmount") {
        Ok(total) => total,
        Err(_) => r.split_num("MaxRegenAmount", "MaxRangeRegenAmount")?,
    };
    // It grows with the health already missing, up to all of it.
    let full_at = written::ENDURING_FULL_AT.value;
    let missing = r.of(Stat::MissingHealthFraction, Scope::Total, 1.0 / full_at);
    let healed = mul(total.clone(), clamp(missing, None, Some(1.0)));
    let regen = over(hit(HitKind::Heal, healed, "MaxRegenAmount"), seconds);
    out.piece(r.name, Trigger::DamageTaken, On::Owner, vec![regen]);
    out.utility(UtilityKind::LaneSustain, r.name, Some(total));
    out.unresolved(r.name, "area, lasting and on-hit damage set it off at the ranged figure for anyone");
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
        let healed = vec![grant(GearStat::HealthPerSecond, constant(r.effect(1)?), None)];
        out.piece(r.name, Trigger::Always, On::Owner, healed).when(Condition::Manaless);
    }
    Ok(())
}

pub fn undaunted(r: &Reader, out: &mut Out) -> Read<()> {
    let mut off = block(DamageFilter::All, constant(r.effect(1)?), None, None);
    if let Effect::Mitigate(flat) = &mut off {
        flat.over_time = Some(r.effect(2)?);
    }
    out.piece(r.name, Trigger::Always, On::Owner, vec![off]);
    Ok(())
}
