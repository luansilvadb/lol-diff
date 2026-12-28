//! Corrections of the time a key takes: the cast that attack speed makes shorter, and the wait
//! between the cast and what it does.

use gamedata::kit::{Channel, Formula, Scope, Stat};

use super::adjust::time;
use super::find::Sheet;
use super::fixes::ability;
use super::piece::{At, Fix, Num};
use super::tune::of;
use crate::formula::algebra;

fn quicker(sheet: &mut Sheet, at: At, formula: Formula) -> Result<(), String> {
    ability(sheet, at)?.quicker_cast = Some(formula);
    Ok(())
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::CastTimeBy(at, name) => {
            let formula = sheet.formula(at, name)?;
            quicker(sheet, at, formula)?;
        }
        Fix::QuickerCast { at, from, least, per_hundredth } => {
            let (from, least) = (sheet.number(from)?, sheet.number(least)?);
            let each = -0.01 / sheet.number(per_hundredth)?.max(f64::EPSILON);
            let saved = algebra::scale(of(Stat::AttackSpeed, Scope::Bonus, false), each);
            let whole = algebra::add(algebra::constant(from), saved);
            ability(sheet, at)?.cast_time = from;
            quicker(sheet, at, algebra::bounded(whole, vec![least], Vec::new()))?;
        }
        Fix::BoostWhileCast(at, stat) => {
            let found = ability(sheet, at)?;
            let seconds = found.quicker_cast.clone().unwrap_or_else(|| algebra::constant(found.cast_time));
            found.boosts.iter_mut().filter(|b| b.stat == stat).for_each(|b| b.duration = Some(seconds.clone()));
            let what = format!("boost {stat:?}");
            found.unresolved.retain(|u| u.what != what);
        }
        Fix::Channeled(at) => {
            ability(sheet, at)?.channel = Some(Channel { walks: false, breaks: true, after: None, at_end: false });
        }
        Fix::ChannelsOn(at, seconds) => {
            let after = Some(sheet.number(seconds)?);
            ability(sheet, at)?.channel = Some(Channel { walks: false, breaks: true, after, at_end: false });
        }
        Fix::BlowsAtEnd(at) => {
            let channel = ability(sheet, at)?.channel.as_mut();
            channel.ok_or_else(|| format!("{at} is not channeled"))?.at_end = true;
        }
        Fix::Flight(at, spell) => {
            let seconds = sheet.number(Num::Flight(spell))?;
            let found = ability(sheet, at)?;
            (found.lands_after, found.missile_speed) = (Some(seconds), None);
        }
        Fix::LandsAfter(at, seconds) => {
            let seconds = algebra::by_rank(&time(sheet, seconds)?).and_then(|ranks| ranks.first().copied());
            let seconds = seconds.ok_or_else(|| format!("no plain wait in {at}"))?;
            ability(sheet, at)?.lands_after = Some(seconds).filter(|seconds| *seconds > 0.0);
        }
        other => return Err(format!("{other:?} is applied elsewhere")),
    }
    Ok(())
}
