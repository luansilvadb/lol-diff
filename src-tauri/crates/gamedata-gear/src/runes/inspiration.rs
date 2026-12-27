//! Inspiration's runes.

use gamedata::gear::{Condition, DamageFilter, Effect, GearStat, Growth, GrowthEvent, On, Source};
use gamedata::gear::{Trigger, UtilityKind};
use gamedata::kit::{BoostStat, Control, ControlKind, Scope, Stat};

use crate::calc::{add, constant};
use crate::make::*;
use crate::written;

pub fn glacial_augment(r: &Reader, out: &mut Out) -> Read<()> {
    let lasts = r.v("SlowZoneDuration")?;
    let slow = Effect::Control(Control {
        kind: ControlKind::Slow,
        duration: constant(lasts),
        longest: None,
        strength: Some(r.calc("SlowZoneCalc")?),
        conditional: false,
    });
    let zone = out.piece(r.name, Trigger::Immobilize, On::Area, vec![slow]);
    zone.cooldown(r.cooldown()?).range(r.v("SlowZoneLength")?);
    out.review(format!("{}: the zones also last as long as the immobilizing did", r.name));
    // Never against the owner, so no `Weaken` can hold it.
    let less = r.v("DmgReduction")? * 100.0;
    out.unresolved(r.name, &format!("enemies in the zones deal {less:.0}% less damage to the owner's allies"));
    Ok(())
}

pub fn spellbook(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Other, r.name, None);
    out.review(format!("{}: swaps summoner spells out of combat, which adds no figure of its own", r.name));
    Ok(())
}

pub fn first_strike(r: &Reader, out: &mut Out) -> Read<()> {
    let more = amplify(r.num("DamageAmp")?, DamageFilter::All, Some(r.v("Duration")?), None);
    out.piece(r.name, Trigger::Hit, On::Owner, vec![more]).cooldown(r.calc("Cooldown")?);
    out.utility(UtilityKind::Gold, r.name, Some(r.num("GoldProcBonus")?));
    // One calculation for both kinds of owner since 17.1, a pair of them before.
    let share = match r.calc("GoldPercent") {
        Ok(share) => share,
        Err(_) => r.split_calc("MeleeItemCalcValue", "RangedItemCalcValue")?,
    };
    out.utility(UtilityKind::Gold, r.name, Some(share));
    out.review(format!("{}: only when the owner strikes first", r.name));
    Ok(())
}

/// Gold and items stolen by the attacks after an ability.
pub fn kleptomancy(r: &Reader, out: &mut Out) -> Read<()> {
    // The least it brings: every attack that finds nothing better.
    let least = r.v("KleptoCharges")? * r.v("GoldToGiveOnFailedLoot")?;
    out.utility(UtilityKind::Gold, r.name, Some(constant(least)));
    let off = r.v("CapstoneDiscountTT")?;
    let why = format!("what else it steals, up to {off}% off the shop: no text says how likely each thing is");
    out.unresolved(r.name, &why);
    Ok(())
}

pub fn hexflash(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::Mobility, r.name, Some(r.num("CooldownTime")?));
    Ok(())
}

pub fn footwear(r: &Reader, out: &mut Out) -> Read<()> {
    let speed = grant(GearStat::MoveSpeed, r.num("AdditionalMovementSpeed")?, None);
    let arrived = Condition::AfterMinutes(r.v("GiveBootsAtMinute")?);
    out.piece(r.name, Trigger::Always, On::Owner, vec![speed]).when(arrived);
    out.utility(UtilityKind::Gold, r.name, Some(r.num("{c07791e4}")?));
    out.review(format!("{}: no boots can be bought before the free pair arrives", r.name));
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
    let level = level("ThirdElixirLevel")?;
    out.unresolved("Elixir of Skill", &format!("an extra ability rank from level {level}, which no effect gives"));
    Ok(())
}

pub fn time_warp_tonic(r: &Reader, out: &mut Out) -> Read<()> {
    out.utility(UtilityKind::LaneSustain, r.name, Some(r.num("RestorationPercentage")?));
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
    let steps = [written::JACK_FIRST.value, written::JACK_SECOND.value];
    for (stacks, force) in steps.into_iter().zip([first, both - first]) {
        let more = grant(GearStat::AdaptiveForce, constant(force), None);
        out.piece(r.name, Trigger::Always, On::Owner, vec![more]).when(Condition::AtLeast(stacks));
    }
    out.unresolved(r.name, "the stacks are the different stats the items give, which no growth event counts");
    Ok(())
}
