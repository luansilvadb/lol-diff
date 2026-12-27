//! Corrections of what a key is aimed at, and of attacks that keep a pace or a strike of their own.

use gamedata::kit::{Attack, Boost, BoostStat, Formula, Scope, Slot, Stat, StatRef, Timing, When};

use super::add::hit;
use super::find::{base, Sheet};
use super::fixes::{ability, hits};
use super::piece::{At, Fix, Name, Num, Piece};
use crate::formula::algebra;
use crate::formula::curve::LEVELS;
use crate::game::Records;
use crate::sheet::attack::MELEE_REACH;
use crate::sheet::Aim;

fn own(stat: Stat) -> gamedata::kit::Formula {
    algebra::stat(StatRef { stat, scope: Scope::Total, target: false }, vec![1.0])
}

// One from that champion level on, nothing before.
fn from_level(sheet: &Sheet, at: At, level: Name) -> Result<Formula, String> {
    let from = sheet.number(Num::Of(at, level))?;
    Ok(algebra::curve((1..=LEVELS).map(|n| if n as f64 >= from { 1.0 } else { 0.0 }).collect()))
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::AimedAs(at, spell) => {
            let found = sheet.records.named(spell).ok_or_else(|| format!("no spell {spell}"))?;
            Aim::of(&sheet.records, found).put(ability(sheet, at)?);
        }
        Fix::Reaches(at, range) => {
            let range = sheet.number(range)?;
            ability(sheet, at)?.range = Some(range).filter(|range| *range > 0.0);
        }
        Fix::Speed(at, speed) => {
            let speed = sheet.number(speed)?;
            ability(sheet, at)?.missile_speed = Some(speed);
        }
        Fix::ChargesTo(at, reach) => {
            let reach = sheet.number(reach)?;
            let charge = ability(sheet, at)?.charge.as_mut().ok_or_else(|| format!("{at} is not held"))?;
            charge.reach = Some(reach);
        }
        Fix::LandsOn(keys, target) => {
            for at in keys {
                ability(sheet, at)?.target = target;
            }
        }
        Fix::Ground(at, after) => {
            let after = sheet.number(after)?;
            super::ground::walked_out_of(ability(sheet, at)?, after).map_err(|why| format!("{at}: {why}"))?;
        }
        Fix::AddShareOf { at, kind, value, of, target } => {
            let share = algebra::scale(sheet.formula(at, value)?, 0.01);
            let whole = algebra::stat(StatRef { stat: of, scope: Scope::Total, target }, vec![1.0]);
            let new = hit(kind, algebra::mul(share, whole), base(value), When::Always, Timing::Instant);
            let found = ability(sheet, at)?;
            found.unresolved.retain(|u| !u.what.contains(base(value)));
            found.hits.push(new);
        }
        Fix::SureCrit { at, name, weight } => {
            // An attack is already worth its chance to crit: what is left is the rest of the way.
            let multiplier = algebra::scale(own(Stat::CritDamage), sheet.number(weight)?);
            let more = algebra::add(multiplier, algebra::constant(-1.0));
            let missing = algebra::add(algebra::constant(1.0), algebra::scale(own(Stat::CritChance), -1.0));
            let formula = algebra::mul(own(Stat::AttackDamage), algebra::mul(more, missing));
            let new = hit(gamedata::kit::HitKind::Physical, formula, name, When::Always, Timing::Instant);
            ability(sheet, at)?.hits.push(new);
        }
        Fix::SureCritShot { at, value, multiplier, weight } => {
            let mut shot = hits(sheet, at, value)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            // The champion's own share of the multiplier is undone: the sure strike keeps the whole.
            let raised = algebra::scale(own(Stat::CritDamage), 1.0 / sheet.number(weight)?);
            let more = algebra::add(raised, algebra::constant(sheet.number(multiplier)? - 3.0));
            (shot.formula, shot.count) = (algebra::mul(shot.formula, more), 1.0);
            ability(sheet, at)?.hits.push(shot);
        }
        Fix::Variant(at, form) => {
            let mut copy = ability(sheet, at)?.clone();
            copy.form = Some(form.to_string());
            sheet.abilities.push(copy);
        }
        Fix::NoCrit(at, name) => hits(sheet, at, name)?.into_iter().for_each(|h| h.crit = false),
        Fix::HitFromLevel(at, value, level) => {
            let from = from_level(sheet, at, level)?;
            for found in hits(sheet, at, value)? {
                found.formula = algebra::mul(std::mem::take(&mut found.formula), from.clone());
            }
        }
        Fix::ReachByLevel(at, steps) => {
            let mut reach = crate::sheet::attack::attack(&sheet.records).range;
            let mut amount = algebra::constant(0.0);
            for (level, range) in steps {
                let whole = sheet.number(Num::Of(at, range))?;
                let more = algebra::scale(from_level(sheet, at, level)?, whole - reach);
                (amount, reach) = (algebra::add(amount, more), whole);
            }
            let boost = Boost { stat: BoostStat::AttackRange, amount, duration: None, ally: false, conditional: false };
            ability(sheet, at)?.boosts.push(boost);
        }
        Fix::RechargeByRank(at, name) => {
            let ranks = algebra::by_rank(&sheet.formula(at, name)?);
            let charges = ability(sheet, at)?.charges.as_mut().ok_or_else(|| format!("{at} has no charges"))?;
            charges.recharge = ranks.ok_or_else(|| format!("{name} of {at} is not a plain number"))?;
        }
        // Applied to the attack, which is no ability: see `attack`.
        Fix::OwnPace(..) => {}
        other => return Err(format!("{other:?} is applied elsewhere")),
    }
    Ok(())
}

/// What the champion's pieces correct in its basic attack.
pub fn attack(sheet: &Sheet, pieces: &[Piece], attack: &mut Attack) -> Result<(), String> {
    for piece in pieces {
        if let Piece::Fix(Fix::OwnPace(at, name)) = piece {
            let grown = algebra::by_rank(&sheet.formula(at, name)?).and_then(|v| v.first().copied());
            attack.base_growth_per_level = Some(grown.ok_or_else(|| format!("{name} of {at} is not a plain number"))?);
        }
        if let Piece::Fix(Fix::ReachByLevel(at, steps)) = piece {
            let mut far = Vec::new();
            for (level, range) in *steps {
                if sheet.number(Num::Of(at, range))? > MELEE_REACH {
                    far.push(sheet.number(Num::Of(at, level))? as u8);
                }
            }
            attack.ranged_from_level = far.into_iter().min();
        }
        // Whoever trades its attack for a key attacks from as far as that key reaches.
        if let Piece::AttackIs { hits } = piece {
            let key = hits.first().and_then(|take| sheet.index(take.0).ok()).and_then(|i| sheet.abilities.get(i));
            let reach = key.filter(|key| key.slot != Slot::P).and_then(|key| key.range);
            if let Some(reach) = reach.filter(|reach| attack.ranged && *reach > attack.range) {
                attack.range = reach;
            }
        }
        if let Piece::Fix(Fix::Shoots(range)) = piece {
            (attack.range, attack.ranged) = (f64::from(*range), true);
        }
    }
    Ok(())
}

/// The same from outside `complement`, which holds no sheet.
pub fn of(records: Records, abilities: &mut Vec<gamedata::kit::Ability>, found: &mut Attack) -> Result<(), String> {
    let pieces = super::table::pieces(records.alias);
    attack(&Sheet { records, abilities }, pieces, found)
}
