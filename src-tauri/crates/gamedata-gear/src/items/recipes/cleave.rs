//! Splash on attacks, the hydras' actives, and the auras that burn whoever is near.

use gamedata::gear::{Effect, On, Trigger, UtilityKind};
use gamedata::kit::{HitKind, Timing};

use crate::calc::{add, scale};
use crate::make::*;
use crate::written;

/// Where the record lets life steal work on the splash and the active, the share it does.
fn drains(r: &Reader) -> Vec<Effect> {
    r.opt("VampAmp").map(|share| Effect::LifeStealApplies { share }).into_iter().collect()
}

pub fn cleave(r: &Reader, out: &mut Out) -> Read<()> {
    // Titanic splashes by health, the rest by attack damage.
    if r.has("OnHitDamageCalc") {
        let first = r.hit(HitKind::Physical, "OnHitDamageCalc")?;
        out.piece(r.name, Trigger::Attack, On::Target, vec![on_hit(first)]);
        let cone = r.hit(HitKind::Physical, "ConeDamageCalc")?;
        out.piece(r.name, Trigger::Attack, On::Splash, vec![damage(cone)]);
    } else {
        let splash = if r.has("CleaveDamage") {
            r.hit(HitKind::Physical, "CleaveDamage")?
        } else {
            let value = r.split_calc("MeleeItemCalcValue", "RangedItemCalcValue")?;
            hit(HitKind::Physical, value, "MeleeItemCalcValue")
        };
        // Stridebreaker's passive reaches less than its active.
        let reach = r.v(if r.has("PassiveRadius") { "PassiveRadius" } else { "CleaveRadius" })?;
        let mut effects = vec![damage(splash)];
        effects.extend(drains(r));
        out.piece(r.name, Trigger::Attack, On::Splash, effects).radius(reach);
    }
    // A cap on how many times one attack sets it off, which never binds in a fight.
    Ok(())
}

fn active_slash(r: &Reader, out: &mut Out, value: &str, radius: &str) -> Read<()> {
    let slash = r.hit(HitKind::Physical, value)?;
    let reach = r.v(radius)?;
    let mut effects = vec![damage(slash)];
    effects.extend(drains(r));
    out.piece(r.name, Trigger::Active, On::Around, effects).active().radius(reach).cooldown(r.cooldown()?);
    Ok(())
}

pub fn crescent(r: &Reader, out: &mut Out) -> Read<()> {
    active_slash(r, out, "PrimaryDamage", "Radius")
}

pub fn heretical_cleave(r: &Reader, out: &mut Out) -> Read<()> {
    active_slash(r, out, "SlashDamageBase", "ActiveRadius")
}

/// The empowered attack deals its figures in place of the passive's, so only what it adds over the
/// passive is kept here.
pub fn titanic_crescent(r: &Reader, out: &mut Out) -> Read<()> {
    let over_passive = |empowered: &str, passive: &str| -> Read<_> {
        let mut extra = r.hit(HitKind::Physical, empowered)?;
        extra.formula = add(extra.formula, scale(r.calc(passive)?, -1.0));
        extra.timing = Timing::NextAttack;
        Ok(extra)
    };
    let first = over_passive("CalcValueC", "OnHitDamageCalc")?;
    let cone = over_passive("CalcValueD", "ConeDamageCalc")?;
    let cooldown = r.cooldown()?;
    let strike = vec![Effect::ResetAttack, damage(first)];
    out.piece(r.name, Trigger::Active, On::Target, strike).active().cooldown(cooldown.clone());
    out.piece(r.name, Trigger::Active, On::Splash, vec![damage(cone)]).active().cooldown(cooldown);
    Ok(())
}

pub fn breaking_shockwave(r: &Reader, out: &mut Out) -> Read<()> {
    let slash = r.hit(HitKind::Physical, "SlashDamage")?;
    let seconds = r.v("Duration")?;
    let effects = vec![damage(slash), slow(-r.v("MSSlow")?, seconds)];
    let reach = r.v("CleaveRadius")?;
    out.piece(r.name, Trigger::Active, On::Around, effects).active().radius(reach).cooldown(r.cooldown()?);
    let speed = boost(gamedata::kit::BoostStat::MoveSpeed, r.num("ActiveMS")?, Some(seconds));
    out.piece(r.name, Trigger::Active, On::Owner, vec![wearing_off(speed)]).active().cooldown(r.cooldown()?);
    out.review(format!("{}: the speed is per champion hit; it decays, and this is its average", r.name));
    Ok(())
}

pub fn immolate(r: &Reader, out: &mut Out) -> Read<()> {
    let burn = r.hit(HitKind::Magic, "DPS")?;
    let seconds = r.v("AuraDuration")?;
    let interval = 1.0 / r.v("TicksPerSecond")?;
    let reach = r.v("Range")?;
    let mut tick = burn;
    tick.formula = scale(tick.formula, interval);
    let aura = vec![every(tick, interval, Some(seconds))];
    out.piece(r.name, Trigger::DamageDealtOrTaken, On::Around, aura).radius(reach);
    out.utility(UtilityKind::Waveclear, r.name, Some(r.calc("DPS")?));
    Ok(())
}

pub fn desolate(r: &Reader, out: &mut Out) -> Read<()> {
    let small = r.hit(HitKind::Magic, "ProcDamageTOOLTIPONLY")?;
    // It goes off where the unit died, not around the owner.
    out.piece(r.name, Trigger::UnitKill, On::Splash, vec![damage(small)]).radius(r.v("ProcAoE")?);
    // A champion's takedown explodes for more, wider.
    let champion = r.hit(HitKind::Magic, "{f002950e}")?;
    out.piece(r.name, Trigger::Takedown, On::Splash, vec![damage(champion)]).radius(r.v("ChampProcAoE")?);
    out.utility(UtilityKind::Waveclear, r.name, Some(r.calc("ProcDamageTOOLTIPONLY")?));
    Ok(())
}

pub fn skipper(r: &Reader, out: &mut Out) -> Read<()> {
    let strike = r.hit(HitKind::Physical, "MaxStackDamage")?;
    let every = written::SKIPPER_EVERY.value.round() as u8;
    out.piece(r.name, Trigger::NthAttack { every }, On::Target, vec![on_hit(strike)]);
    out.utility(UtilityKind::Structures, r.name, Some(r.calc("MaxStackDamageVSStructures")?));
    Ok(())
}

pub fn boarding_party(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Structures, r.name, Some(r.calc("BonusMinionResists")?));
    Ok(())
}
