//! Precision's minor runes.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Ramp, RampBy, Source};
use gamedata::gear::{Trigger, UtilityKind};
use gamedata::kit::{HitKind, Scope, Stat};
use lazy_regex::regex_captures;

use crate::calc::{add, scale};
use crate::make::*;
use crate::written;

pub fn absorb_life(r: &Reader, out: &mut Out) -> Read<()> {
    let heal = r.hit(HitKind::Heal, "HealAmount")?;
    out.utility(UtilityKind::LaneSustain, r.name, Some(heal.formula.clone()));
    out.piece(r.name, Trigger::Kill, On::Owner, vec![damage(heal)]);
    Ok(())
}

pub fn triumph(r: &Reader, out: &mut Out) -> Read<()> {
    let missing = r.of(Stat::MissingHealth, Scope::Total, r.v("MissingHealthRestored")?);
    let amount = add(r.calc("MaxHealthCalc")?, missing);
    let heal = damage(hit(HitKind::Heal, amount, "Triumph"));
    let later = delayed(written::TRIUMPH_DELAY.value, vec![heal]);
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![later]);
    out.utility(UtilityKind::Gold, r.name, Some(r.num("BonusGold")?));
    Ok(())
}

pub fn presence_of_mind(r: &Reader, out: &mut Out) -> Read<()> {
    let energy = Effect::RestoreEnergy { energy: r.v("EnergyRestore")? };
    let mut mana = r.calc("RegenAmount")?;
    if r.ranged {
        // Told only in the text.
        let found = regex_captures!(r"\((\d+)% for ranged\)", r.text);
        let percent: f64 = found.and_then(|(_, n)| n.parse().ok()).ok_or("no figure for ranged owners")?;
        mana = scale(mana, percent / 100.0);
    }
    let on_damage = vec![Effect::Restore { mana }, energy];
    out.piece(r.name, Trigger::Damage, On::Owner, on_damage).cooldown(r.num("CooldownDuration")?);
    let share = r.of(Stat::Mana, Scope::Total, r.v("PercentManaRestore")?);
    out.piece(r.name, Trigger::Takedown, On::Owner, vec![Effect::Restore { mana: share }]);
    Ok(())
}

// Stacks of "Legend", earned by points from whatever dies.
fn legend(r: &Reader, per_stack: Vec<Effect>, at_max: Vec<Effect>) -> Read<Growth> {
    let points = r.v("LegendPointsPerStack")?;
    let champion = r.v("ChampionTakedownValue")? / points;
    let epic = r.v("EpicMonsterTakedownValue")? / points;
    let large = r.v("LargeMonsterKillValue")? / points;
    let minion = r.v("MinionKillValue")? / points;
    let source = |event, units| Source { event, units };
    Ok(Growth {
        name: r.name.to_string(),
        per_unit: per_stack,
        max: Some(r.v("MaxLegendStacks")?),
        sources: vec![
            source(GrowthEvent::Takedown, champion),
            source(GrowthEvent::EpicMonsterKill, epic),
            source(GrowthEvent::LargeMonsterKill, large),
            source(GrowthEvent::MinionKill, minion),
        ],
        at_max,
        ..Growth::default()
    })
}

pub fn alacrity(r: &Reader, out: &mut Out) -> Read<()> {
    let base = grant(GearStat::AttackSpeed, r.num("AttackSpeedBase")?, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![base]);
    let step = grant(GearStat::AttackSpeed, r.num("AttackSpeedPerStack")?, None);
    let grown = legend(r, vec![step], Vec::new())?;
    out.growth.push(grown);
    Ok(())
}

pub fn haste(r: &Reader, out: &mut Out) -> Read<()> {
    if let Some(base) = r.opt("HasteBase") {
        let base = grant(GearStat::BasicHaste, crate::calc::constant(base), None);
        out.piece(r.name, Trigger::Always, On::Owner, vec![base]);
    }
    let step = grant(GearStat::BasicHaste, r.num("HastePerStack")?, None);
    let grown = legend(r, vec![step], Vec::new())?;
    out.growth.push(grown);
    Ok(())
}

pub fn bloodline(r: &Reader, out: &mut Out) -> Read<()> {
    // Written in percent, where the other two Legends keep shares.
    let step = grant(GearStat::LifeSteal, scale(r.num("LifeStealPerStack")?, 0.01), None);
    let full = grant(GearStat::Health, r.num("BonusHealth")?, None);
    let grown = legend(r, vec![step], vec![full])?;
    out.growth.push(grown);
    Ok(())
}

pub fn coup_de_grace(r: &Reader, out: &mut Out) -> Read<()> {
    let more = amplify(r.num("BonusPercentDamage")?, DamageFilter::All, None, None);
    let low = Condition::TargetBelow(r.v("EnemyHealthPercentageThreshold")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]).when(low);
    Ok(())
}

pub fn cut_down(r: &Reader, out: &mut Out) -> Read<()> {
    let more = amplify(r.num("BonusPercentDamage")?, DamageFilter::All, None, None);
    let healthy = Condition::TargetAbove(r.v("EnemyHealthPercentageThreshold")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]).when(healthy);
    Ok(())
}

pub fn last_stand(r: &Reader, out: &mut Out) -> Read<()> {
    let starts = r.v("HealthThresholdStart")?;
    let ramp = Ramp {
        by: RampBy::OwnerHealth,
        from: starts,
        to: r.v("HealthThresholdEnd")?,
        least: r.v("MinBonusDamagePercent")?,
    };
    let more = amplify(r.num("MaxBonusDamagePercent")?, DamageFilter::All, None, Some(ramp));
    out.piece(r.name, Trigger::Always, On::Owner, vec![more]).when(Condition::OwnerBelow(starts));
    Ok(())
}
