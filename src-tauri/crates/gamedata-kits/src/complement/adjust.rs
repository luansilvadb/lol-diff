//! Small corrections of states, movement, controls and bonuses already in the sheet.

use gamedata::kit::{
    Boost, BoostStat, Control, ControlKind, CooldownByAttackSpeed, Formula, Leap, LeapTo, Scope, Stat, StatRef, Timing,
    When,
};

use super::find::Sheet;
use super::fixes::{ability, hits};
use super::piece::{At, Fix, Num};
use crate::formula::algebra;

/// A time: a value of the records is kept by rank and level.
pub fn time(sheet: &Sheet, seconds: Num) -> Result<Formula, String> {
    match seconds {
        Num::Of(at, name) => sheet.formula(at, name),
        other => sheet.number(other).map(algebra::constant),
    }
}

fn boosts<'a>(sheet: &'a mut Sheet, at: At, stat: BoostStat) -> Result<Vec<&'a mut Boost>, String> {
    let found: Vec<&mut Boost> = ability(sheet, at)?.boosts.iter_mut().filter(|b| b.stat == stat).collect();
    if found.is_empty() {
        return Err(format!("no boost {stat:?} in {at}"));
    }
    Ok(found)
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::DropState(at, kind) => {
            let states = &mut ability(sheet, at)?.states;
            let before = states.len();
            states.retain(|s| s.kind != kind);
            if states.len() == before {
                return Err(format!("no state {kind:?} in {at}"));
            }
        }
        Fix::DropDash(at) => {
            ability(sheet, at)?.dash.take().ok_or_else(|| format!("no dash in {at}"))?;
        }
        Fix::Dash { at, distance, blink } => {
            let distance = distance.map(|n| sheet.number(n)).transpose()?;
            let found = ability(sheet, at)?;
            // What the words said it is good for stays.
            let to = found.dash.map(|dash| dash.to).unwrap_or_default();
            found.dash = Some(Leap { distance, blink, to, with: None, barefoot: None });
        }
        Fix::DashWith { at, distance, barefoot, with } => {
            let distance = Some(sheet.number(distance)?);
            let barefoot = barefoot.map(|n| sheet.number(n)).transpose()?;
            ability(sheet, at)?.dash =
                Some(Leap { distance, blink: false, to: LeapTo::Free, with: Some(with), barefoot });
        }
        Fix::UpTo(at, kind, seconds) => {
            let longest = time(sheet, seconds)?;
            let controls = &mut ability(sheet, at)?.controls;
            let found = controls.iter_mut().find(|c| c.kind == kind).ok_or_else(|| format!("no {kind:?} in {at}"))?;
            found.longest = Some(longest);
        }
        Fix::AddSlow { at, percent, seconds } => {
            let strength = Some(algebra::scale(sheet.formula(at, percent)?, 0.01));
            let duration = time(sheet, seconds)?;
            let new = Control { kind: ControlKind::Slow, duration, longest: None, strength, conditional: false };
            ability(sheet, at)?.controls.push(new);
        }
        Fix::ToAlly(at, stat) => boosts(sheet, at, stat)?.into_iter().for_each(|b| b.ally = true),
        Fix::CertainBoost(at, stat) => boosts(sheet, at, stat)?.into_iter().for_each(|b| b.conditional = false),
        Fix::NextAttack(at, name) => {
            hits(sheet, at, name)?.into_iter().for_each(|h| (h.timing, h.when) = (Timing::NextAttack, When::Always));
        }
        Fix::WrittenBoost { at, stat, percent, seconds } => {
            let duration = seconds.map(|n| time(sheet, n)).transpose()?;
            let amount = algebra::constant(f64::from(percent) / 100.0);
            ability(sheet, at)?.boosts.push(Boost { stat, amount, duration, ally: false, conditional: false });
        }
        Fix::SlowByMissingHealth(at, most) => {
            let most = algebra::scale(sheet.formula(at, most)?, 0.01);
            let max = algebra::by_rank(&most).ok_or_else(|| format!("no plain most in {at}"))?;
            let missing = StatRef { stat: Stat::MissingHealthFraction, scope: Scope::Total, target: true };
            let mut strength = algebra::stat(missing, vec![1.0]);
            strength.max = max;
            let controls = &mut ability(sheet, at)?.controls;
            let slow = controls.iter_mut().find(|c| c.kind == ControlKind::Slow);
            slow.ok_or_else(|| format!("no slow in {at}"))?.strength = Some(strength);
        }
        Fix::CooldownByAttackSpeed { at, per_bonus, at_most } => {
            let by = CooldownByAttackSpeed { per_bonus: sheet.number(per_bonus)?, at_most: sheet.number(at_most)? };
            ability(sheet, at)?.cooldown_by_attack_speed = Some(by);
        }
        own @ (Fix::BoostFullAt { .. }
        | Fix::AsLongAs(..)
        | Fix::BoostLasts(..)
        | Fix::ShredLasts(..)
        | Fix::ShieldLasts(..)
        | Fix::OfOwn(..)
        | Fix::OfTarget(..)
        | Fix::AgainByAttack(..)
        | Fix::AsKind { .. }
        | Fix::AddShareOfAttack(..)
        | Fix::GivenBack(..)
        | Fix::GivenBackByCrit { .. }
        | Fix::Certain(..)
        | Fix::OnlyMore { .. }
        | Fix::OncePerEarlier { .. }
        | Fix::HealsDealt(..)
        | Fix::AddOnCrit { .. }) => super::shape::apply(sheet, own)?,
        other => super::tune::apply(sheet, other)?,
    }
    Ok(())
}
