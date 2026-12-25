//! The jungle companions, which only do their part once grown.

use gamedata::gear::{Condition, DamageFilter, Growth, GrowthEvent, On, Source, Trigger, UtilityKind};
use gamedata::kit::{HitKind, Scope, Stat};

use crate::calc::constant;
use crate::make::*;

/// What it takes to grow: one unit for each monster camp's worth of kills.
fn growth(r: &Reader, out: &mut Out) -> Read<f64> {
    let full = r.v("TotalCounters")?;
    let sources = vec![
        Source { event: GrowthEvent::MonsterKill, units: r.v("MonsterKillAmount")? },
        Source { event: GrowthEvent::EpicMonsterKill, units: r.v("EpicKillAmount")? },
        Source { event: GrowthEvent::Takedown, units: r.v("ChampKillAmount")? },
    ];
    out.growth.push(Growth { name: r.name.to_string(), max: Some(full), sources, ..Default::default() });
    r.opt("Breakpoint1");
    r.calc("ManaRestoreForTooltip").ok();
    Ok(full)
}

fn scorchclaw(r: &Reader, out: &mut Out, grown: f64) -> Read<()> {
    let seconds = r.v("AvatarBurnDuration")?;
    let total = r.of_target(Stat::Health, r.v("AvatarMaxHPBurnTotal")?);
    let burn = hit(HitKind::True, total, "AvatarMaxHPBurnTotal");
    let chill = slow(r.v("AvatarSlowAmount")?, r.v("AvatarSlowDuration")?);
    // The bar fills by itself this fast; moving fills it sooner.
    let every = r.v("AvatarMaxStacks")? / (r.v("StacksPerHalfSec")? * 2.0);
    let reach = r.v("AvatarAoERadius")?;
    out.piece(r.name, Trigger::Damage, On::Area, vec![over(burn, seconds), chill])
        .when(Condition::AtLeast(grown))
        .radius(reach)
        .cooldown(constant(every));
    r.opt("AvatarDistPerStack");
    r.opt("AvatarTickRatePerXSeconds");
    out.review(format!("{}: the burn's recharge comes from the stack bar, which movement also fills", r.name));
    Ok(())
}

fn mosstomper(r: &Reader, out: &mut Out, grown: f64) -> Read<()> {
    let value = hit(HitKind::Shield, r.calc("MaxShield")?, "MaxShield");
    let calm = Trigger::OutOfCombat { seconds: r.v("AvatarDamageCD")? };
    let effects = vec![shield(value, DamageFilter::All, None)];
    out.piece(r.name, calm, On::Owner, effects).when(Condition::AtLeast(grown));
    r.opt("FallOffBuffDuration");
    Ok(())
}

pub fn companions(r: &Reader, out: &mut Out) -> Read<()> {
    let grown = growth(r, out)?;
    if r.has("AvatarMaxHPBurnTotal") {
        scorchclaw(r, out, grown)?;
    } else if r.has("MaxShield") || r.has("AvatarDamageCD") {
        mosstomper(r, out, grown)?;
    } else {
        let speed = r.of(Stat::MoveSpeed, Scope::Total, r.v("AvatarCampMoveSpeed")?);
        out.utility(UtilityKind::Mobility, r.name, Some(speed));
        r.opt("CampMSDuration");
        r.opt("AvatarEnhancedCampMS");
    }
    if r.has("Omnivamp") {
        out.utility(UtilityKind::Jungle, r.name, Some(r.num("Omnivamp")?));
    }
    Ok(())
}
