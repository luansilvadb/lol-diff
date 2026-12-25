//! Mage damage over time, and damage that grows the longer a fight lasts.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, On, Ramp, RampBy, Trigger, UtilityKind};
use gamedata::kit::{Formula, HitKind, Scope, Stat};

use crate::calc::{constant, scale};
use crate::make::*;

/// A burn in the game's own ticks: `per_second` every second, for the record's `BurnDuration`.
fn ticking(r: &Reader, per_second: Formula, source: &str) -> Read<Effect> {
    let seconds = r.v("BurnDuration")?;
    let interval = r.v("TickFrequency")?;
    let tick = hit(HitKind::Magic, scale(per_second, interval), source);
    Ok(every(tick, interval, Some(seconds)))
}

pub fn inflame(r: &Reader, out: &mut Out) -> Read<()> {
    let burn = ticking(r, r.num("BurnFlatDamagePerSecond")?, "BurnFlatDamagePerSecond")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![burn]);
    out.utility(UtilityKind::Jungle, r.name, Some(r.num("MonsterDamageBonus")?));
    Ok(())
}

pub fn torment(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.of_target(Stat::Health, r.v("BurnPercentHealthDamage")?);
    let burn = ticking(r, share, "BurnPercentHealthDamage")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![burn]);
    Ok(())
}

/// More damage for every second in combat, up to a cap.
fn rising(r: &Reader, out: &mut Out, per_second: &str, cap: &str) -> Read<f64> {
    let most = r.v(cap)?;
    let full = most / r.v(per_second)?;
    let ramp = Ramp { by: RampBy::CombatSeconds, from: 0.0, to: full, least: 0.0 };
    let effect = amplify(constant(most), DamageFilter::All, None, Some(ramp));
    out.piece(r.name, Trigger::Always, On::Owner, vec![effect]);
    Ok(full)
}

pub fn suffering(r: &Reader, out: &mut Out) -> Read<()> {
    rising(r, out, "DamageIncreasePerSecond", "DamageIncreaseMax").map(|_| ())
}

pub fn madness(r: &Reader, out: &mut Out) -> Read<()> {
    rising(r, out, "DamageIncreasePerSecond", "DamageIncreaseMax").map(|_| ())
}

pub fn void_corruption(r: &Reader, out: &mut Out) -> Read<()> {
    let full = rising(r, out, "EternityDamageIncreasePerSecond", "EternityDamageIncreaseMax")?;
    let vamp = r.split_num("VampAmountMelee", "VampAmountRanged")?;
    let drain = vec![grant(GearStat::Omnivamp, vamp, None)];
    out.piece(r.name, Trigger::Always, On::Owner, drain).when(Condition::InCombat(full));
    Ok(())
}

pub fn void_infusion(r: &Reader, out: &mut Out) -> Read<()> {
    let amount = r.of(Stat::Health, Scope::Bonus, r.v("HealthToAPConversionPercent")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![convert(GearStat::AbilityPower, amount)]);
    Ok(())
}

pub fn baleful_blaze(r: &Reader, out: &mut Out) -> Read<()> {
    let burn = ticking(r, r.calc("BurnDamagePerSecondCalc")?, "BurnDamagePerSecondCalc")?;
    out.piece(r.name, Trigger::AbilityHit, On::Target, vec![burn]);
    out.utility(UtilityKind::Waveclear, r.name, Some(r.calc("MinionBurnCalc")?));
    out.utility(UtilityKind::Jungle, r.name, Some(r.calc("MonsterBurnCalc")?));
    Ok(())
}

pub fn blackfire(r: &Reader, out: &mut Out) -> Read<()> {
    let share = r.v("APPerStack")?;
    let seconds = r.v("BurnDuration")?;
    // The share is per champion burning, however often it is hit: against one, it comes once.
    let gain = vec![multiply(GearStat::AbilityPower, Scope::Total, share)];
    out.piece(r.name, Trigger::AbilityHit, On::Owner, vec![Effect::Lasting { seconds, effects: gain }]);
    out.unresolved(r.name, "each further champion burning adds as much again, which no piece can count");
    Ok(())
}

pub fn cinderbloom(r: &Reader, out: &mut Out) -> Read<()> {
    let more = r.num("SpellItemDamageAmp")?;
    let below = r.v("HealthThreshold")?;
    let effect = amplify(more, DamageFilter::MagicAndTrue, None, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![effect]).when(Condition::TargetBelow(below));
    out.review(format!("{}: summoner spells are not amplified", r.name));
    Ok(())
}

pub fn vile_decay(r: &Reader, out: &mut Out) -> Read<()> {
    let seconds = r.v("DebuffDuration")?;
    let cut = vec![shred(None, Some(r.v("ShredPerStack")?), true, seconds)];
    let stacks = stacking(r.v("MaxStacks")?, Some(seconds), cut, Vec::new());
    let cooldown = r.num("InternalCD")?;
    let piece = out.piece(r.name, Trigger::AbilityHit, On::Target, vec![stacks]);
    piece.cooldown_each(cooldown).when(Condition::DamageIsMagic);
    Ok(())
}
