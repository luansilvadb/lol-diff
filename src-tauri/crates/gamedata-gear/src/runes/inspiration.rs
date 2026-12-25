//! Inspiration's runes.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Source};
use gamedata::gear::{Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Control, ControlKind, Scope, Stat};

use crate::calc::{add, constant};
use crate::make::*;

/// Jack of All Trades' thresholds, told only in its text.
const JACK_STEPS: [f64; 2] = [5.0, 10.0];

pub fn glacial_augment(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = r.v("SlowZoneDuration")?;
    let slow = Effect::Control(Control {
        kind: ControlKind::Slow,
        duration: constant(lasts),
        longest: None,
        strength: Some(r.calc("SlowZoneCalc")?),
        conditional: false,
    });
    let weaken = Effect::Weaken { amount: r.num("DmgReduction")?, seconds: Some(lasts) };
    let zone = out.piece(r.name, Trigger::Immobilize, On::Area, vec![slow, weaken]);
    zone.cooldown(r.cooldown()?).range(r.v("SlowZoneLength")?);
    out.review(format!("{}: the zones also last as long as the immobilizing did", r.name));
    out.review(format!("{}: the enemies' damage drops only against the owner's allies", r.name));
    for shape in ["SlowZoneWidth", "RayCount", "BeamPosIndent", "CCCarryOverRatio"] {
        r.opt(shape);
    }
    Ok(())
}

pub fn spellbook(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Other, r.name, None);
    out.review(format!("{}: swaps summoner spells out of combat, which adds no figure of its own", r.name));
    r.opt("ShardFirstMinutes");
    r.opt("ShardRechargeReductionSeconds");
    r.opt("NumSummonersBeforeRepeat");
    Ok(())
}

pub fn first_strike(r: &Reader, out: &mut Out) -> Read<()> {
    let more = amplify(r.num("DamageAmp")?, DamageFilter::All, Some(r.v("Duration")?), None);
    out.piece(r.name, Trigger::Hit, On::Owner, vec![more]).cooldown(r.calc("Cooldown")?);
    out.utility(UtilityKind::Gold, r.name, Some(r.num("GoldProcBonus")?));
    let share = r.split_calc("MeleeItemCalcValue", "RangedItemCalcValue")?;
    out.utility(UtilityKind::Gold, r.name, Some(share));
    out.review(format!("{}: only when the owner strikes first", r.name));
    Ok(())
}

pub fn hexflash(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Mobility, r.name, Some(r.num("CooldownTime")?));
    r.opt("ChannelDuration");
    r.opt("ChampionCombatCooldown");
    r.opt("MinimumChannelDuration");
    Ok(())
}

pub fn footwear(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = grant(GearStat::MoveSpeed, r.num("AdditionalMovementSpeed")?, None);
    let arrived = Condition::AfterMinutes(r.v("GiveBootsAtMinute")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![speed]).when(arrived);
    out.utility(UtilityKind::Gold, r.name, Some(r.num("{c07791e4}")?));
    out.review(format!("{}: no boots can be bought before the free pair arrives", r.name));
    r.opt("SecondsSoonerPerTakedown");
    Ok(())
}

pub fn cash_back(r: &Reader, out: &mut Out) -> Read<()> {
    // A share of each legendary item's price.
    out.utility(UtilityKind::Gold, r.name, Some(r.num("PercentRefund")?));
    Ok(())
}

pub fn triple_tonic(r: &Reader, out: &mut Out) -> Read<()> {
    let level = |name: &str| r.v(name).map(|v| v.round() as u8);
    let lasts = r.v("Duration")?;
    let force = grant(GearStat::AdaptiveForce, r.num("AdaptiveAmount")?, Some(lasts));
    let drink = out.piece("Elixir of Force", Trigger::Active, On::Owner, vec![force]);
    drink.when(Condition::MinLevel(level("SecondElixirLevel")?)).when(Condition::OncePerGame).active();
    out.utility(UtilityKind::Gold, "Elixir of Avarice", Some(r.num("GoldAmount")?));
    out.utility(UtilityKind::Waveclear, "Elixir of Avarice", Some(r.num("OnHitDamage")?));
    out.utility(UtilityKind::Other, "Elixir of Skill", None);
    r.opt("FirstElixirLevel");
    r.opt("ThirdElixirLevel");
    Ok(())
}

pub fn time_warp_tonic(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::LaneSustain, r.name, Some(r.num("RestorationPercentage")?));
    r.opt("Cooldown");
    Ok(())
}

pub fn biscuits(r: &Reader, out: &mut Out) -> Read<()> {
    let every = r.v("BiscuitMinuteInterval")?;
    let until = r.v("SwapOverMinute")?;
    out.growth.push(Growth {
        name: r.name.to_string(),
        per_unit: vec![grant(GearStat::Health, r.num("PermanentHP")?, None)],
        max: Some((until / every).round()),
        sources: vec![Source { event: GrowthEvent::Minute, units: 1.0 / every }],
        seconds_to_max: Some(until * 60.0),
        ..Growth::default()
    });
    let share = r.of(Stat::Health, Scope::Total, r.v("HealthHealPercent")?);
    out.utility(UtilityKind::LaneSustain, r.name, Some(add(r.num("FlatHeal")?, share)));
    r.opt("DurationOfEffect");
    r.opt("MaximumHealIncrease");
    Ok(())
}

pub fn cosmic_insight(r: &Reader, out: &mut Out) -> Read<()> {
    let summoner = grant(GearStat::SummonerHaste, r.num("SummonerHaste")?, None);
    let items = grant(GearStat::ItemHaste, r.num("ItemHaste")?, None);
    out.piece(r.name, Trigger::Always, On::Owner, vec![summoner, items]);
    Ok(())
}

pub fn approach_velocity(r: &Reader, out: &mut Out) -> Read<()> {
    let full = r.v("MovementSpeedPercentBonus")?;
    // Half towards anyone impaired nearby, the whole towards one the owner impaired.
    let half = boost(BoostStat::MoveSpeed, constant(full / 2.0), None);
    let piece = out.piece(r.name, Trigger::Always, On::Owner, vec![half]);
    piece.when(Condition::TargetImpaired).when(Condition::TargetWithin(r.v("ActivationDistance")?));
    let other = boost(BoostStat::MoveSpeed, constant(full / 2.0), None);
    out.piece(r.name, Trigger::Impair, On::Owner, vec![other]);
    out.review(format!("{}: only while moving towards them", r.name));
    Ok(())
}

pub fn jack_of_all_trades(r: &Reader, out: &mut Out) -> Read<()> {
    let haste = grant(GearStat::AbilityHaste, r.num("HastePerStack")?, None);
    // One unit per different stat the items give.
    out.growth.push(Growth { name: r.name.to_string(), per_unit: vec![haste], ..Growth::default() });
    let first = r.v("{1b48f5ea}")?;
    let both = r.v("{55d14eea}")?;
    for (stacks, force) in JACK_STEPS.into_iter().zip([first, both - first]) {
        let more = grant(GearStat::AdaptiveForce, constant(force), None);
        out.piece(r.name, Trigger::Always, On::Owner, vec![more]).when(Condition::AtLeast(stacks));
    }
    out.review(format!("{}: a stack for each different stat the items give", r.name));
    Ok(())
}
