//! Finer corrections of how much: how a hit, a slow or a bonus scales.

use gamedata::kit::{Factor, Formula, HitKind, Scope, Stat, StatRef, Timing, When};

use super::find::{base, Sheet};
use super::fixes::{ability, gain, hits};
use super::piece::{At, Fix, Name, Num};
use crate::formula::algebra;

pub fn of(stat: Stat, scope: Scope, target: bool) -> Formula {
    algebra::stat(StatRef { stat, scope, target }, vec![1.0])
}

pub fn times(sheet: &mut Sheet, at: At, name: Name, by: &Formula) -> Result<(), String> {
    for found in hits(sheet, at, name)? {
        found.formula = algebra::mul(std::mem::take(&mut found.formula), by.clone());
    }
    Ok(())
}

// Champion levels at which the ultimate gains a rank; a fourth rank is there from the start.
fn rank_at(level: u8, ranks: usize) -> usize {
    let learned = [6, 11, 16].iter().filter(|from| level >= **from).count();
    (learned + ranks.saturating_sub(3)).clamp(1, ranks.max(1))
}

/// The value of each of the ultimate's ranks at each champion level, level 1 first; none without one.
pub fn over_levels(ranked: &[f64], ranks: usize) -> Vec<f64> {
    let at = |level: u8| ranked.get(rank_at(level, ranks) - 1).or(ranked.last()).copied();
    (1..=20).filter_map(at).collect()
}

/// A value that grows with the ultimate's rank, over the champion's level instead.
pub fn by_level(formula: Formula) -> Formula {
    let mut whole = Formula::default();
    for term in formula.terms {
        let ranks = term.coef.len();
        let coef = |level: u8| term.coef.get(rank_at(level, ranks) - 1).copied().unwrap_or_default();
        let own = |level: u8| term.level.get(usize::from(level) - 1).or(term.level.last()).copied().unwrap_or(1.0);
        let mut grown = algebra::curve((1..=20).map(|level| coef(level) * own(level)).collect());
        grown.terms.iter_mut().for_each(|t| t.factors.clone_from(&term.factors));
        whole = algebra::add(whole, grown);
    }
    whole
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::Crit(at, name) => hits(sheet, at, name)?.into_iter().for_each(|h| h.crit = true),
        Fix::CritWeight(at, name, weight) => {
            let weight = sheet.number(weight)?;
            let chance = algebra::scale(of(Stat::CritChance, Scope::Total, false), weight);
            let past_one = algebra::add(of(Stat::CritDamage, Scope::Total, false), algebra::constant(-1.0));
            let grown = algebra::add(algebra::constant(1.0), algebra::mul(chance, past_one));
            times(sheet, at, name, &grown)?;
            hits(sheet, at, name)?.into_iter().for_each(|h| h.crit = true);
        }
        Fix::CritSplit(at, name, part) => super::critical::split(sheet, at, name, part)?,
        Fix::OnHit(at, name) => hits(sheet, at, name)?.into_iter().for_each(|h| h.on_hit = true),
        Fix::Scale(at, name, by) => {
            let by = algebra::constant(sheet.number(by)?);
            times(sheet, at, name, &by)?;
        }
        Fix::MoreByAttackSpeed { at, value, base, per } => {
            let further = 1.0 / sheet.number(per)?.max(f64::EPSILON);
            let count = algebra::add(
                algebra::constant(sheet.number(base)?),
                algebra::scale(of(Stat::AttackSpeed, Scope::Bonus, false), further),
            );
            times(sheet, at, value, &count)?;
            hits(sheet, at, value)?.into_iter().for_each(|h| h.count = 1.0);
        }
        Fix::ByMissingHealth { at, value, target, most, full } => {
            let (most, full) = (sheet.number(most)?, sheet.number(full)?.max(f64::EPSILON));
            let missing = algebra::scale(of(Stat::MissingHealthFraction, Scope::Total, target), 1.0 / full);
            let reached = algebra::bounded(missing, Vec::new(), vec![1.0]);
            let part = algebra::scale(algebra::factor(Factor::Part(Box::new(reached))), most);
            times(sheet, at, value, &algebra::add(algebra::constant(1.0), part))?;
        }
        Fix::ByUltimate { at, hit, value } => {
            let grown = by_level(sheet.formula("R", value)?);
            hits(sheet, at, hit)?.into_iter().for_each(|h| h.formula = grown.clone());
        }
        Fix::BoostByUltimate { at, stat, value } => {
            let grown = algebra::scale(by_level(sheet.formula("R", value)?), 0.01);
            let boosts = &mut ability(sheet, at)?.boosts;
            let found =
                boosts.iter_mut().find(|b| b.stat == stat).ok_or_else(|| format!("no boost {stat:?} in {at}"))?;
            found.amount = grown;
        }
        Fix::GrowsTo { at, low, high, target, full } => {
            let full = sheet.number(full)?.max(f64::EPSILON);
            // The hits as the sheet has them, which may already count several shots.
            let shown = |sheet: &mut Sheet, name| match hits(sheet, at, name) {
                Ok(found) => found.first().map(|h| h.formula.clone()).ok_or_else(|| format!("no hit {name} in {at}")),
                Err(_) => sheet.formula(at, name),
            };
            let (least, most) = (shown(sheet, low)?, shown(sheet, high)?);
            let missing = algebra::scale(of(Stat::MissingHealthFraction, Scope::Total, target), 1.0 / full);
            let reached = algebra::factor(Factor::Part(Box::new(algebra::bounded(missing, Vec::new(), vec![1.0]))));
            let more = algebra::mul(algebra::add(most, algebra::scale(least.clone(), -1.0)), reached);
            let grown = algebra::add(least, more);
            hits(sheet, at, low)?.into_iter().for_each(|h| h.formula = grown.clone());
        }
        Fix::UsuallyLess(at, name, share) => {
            let share = sheet.number(share)?;
            let mut best = hits(sheet, at, name)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            best.when = When::AtBest;
            times(sheet, at, name, &algebra::constant(share))?;
            ability(sheet, at)?.hits.push(best);
        }
        Fix::StrengthByUltimate(at, kind, percent) => {
            let strength = algebra::scale(by_level(sheet.formula("R", percent)?), 0.01);
            let controls = &mut ability(sheet, at)?.controls;
            let found = controls.iter_mut().find(|c| c.kind == kind).ok_or_else(|| format!("no {kind:?} in {at}"))?;
            found.strength = Some(strength);
        }
        Fix::PerPoint { to, gain: wanted } => {
            let mut each = gain(sheet, wanted, None)?;
            let ranks = ability(sheet, to)?.ranks;
            each.amount = algebra::mul(each.amount, algebra::per_rank((1..=ranks).map(f64::from).collect()));
            ability(sheet, to)?.boosts.push(each);
        }
        Fix::NoOnHit(at, name) => hits(sheet, at, name)?.into_iter().for_each(|h| h.on_hit = false),
        Fix::BoostByMissingHealth(at, stat) => {
            let missing = of(Stat::MissingHealthFraction, Scope::Total, false);
            for found in ability(sheet, at)?.boosts.iter_mut().filter(|b| b.stat == stat) {
                found.amount = algebra::mul(std::mem::take(&mut found.amount), missing.clone());
            }
        }
        Fix::PerCount { at, value, counter, each, every } => {
            let held = algebra::factor(Factor::Stacks(counter.to_string()));
            let every = sheet.number(Num::Of(at, every))?.max(1.0);
            let more = algebra::mul(algebra::scale(sheet.formula(at, each)?, 1.0 / every), held);
            for found in hits(sheet, at, value)? {
                found.formula = algebra::add(std::mem::take(&mut found.formula), more.clone());
            }
        }
        Fix::OnlyWith(at, value, counter) => {
            let held = algebra::factor(Factor::Stacks(counter.to_string()));
            for found in hits(sheet, at, value)? {
                found.formula = algebra::mul(std::mem::take(&mut found.formula), held.clone());
            }
        }
        Fix::PartlyTrue { at, value, share } => {
            let part = algebra::scale(sheet.formula(at, share)?, 0.01);
            let rest = algebra::add(algebra::constant(1.0), algebra::scale(part.clone(), -1.0));
            let attack = of(Stat::AttackDamage, Scope::Total, false);
            let mut whole = hits(sheet, at, value)?.first().map(|h| (**h).clone()).ok_or("no hit")?;
            whole.formula = algebra::add(std::mem::take(&mut whole.formula), attack);
            (whole.when, whole.timing) = (When::Always, Timing::NextAttack);
            (whole.replaces_attack, whole.crit) = (true, false);
            let mut pure = whole.clone();
            (pure.kind, pure.formula) = (HitKind::True, algebra::mul(pure.formula, part));
            whole.formula = algebra::mul(whole.formula, rest);
            let found = ability(sheet, at)?;
            found.hits.retain(|h| base(&h.source) != value);
            found.hits.extend([whole, pure]);
        }
        Fix::Strength(at, kind, percent) => {
            let strength = algebra::scale(sheet.formula(at, percent)?, 0.01);
            let controls = &mut ability(sheet, at)?.controls;
            let found = controls.iter_mut().find(|c| c.kind == kind).ok_or_else(|| format!("no {kind:?} in {at}"))?;
            found.strength = Some(strength);
        }
        Fix::SelfToo(at, stat) => {
            let boosts = &mut ability(sheet, at)?.boosts;
            let mut own = boosts.iter().find(|b| b.stat == stat && b.ally).cloned();
            let own = own.as_mut().ok_or_else(|| format!("no boost {stat:?} to an ally in {at}"))?;
            (own.ally, own.conditional) = (false, false);
            boosts.push(own.clone());
        }
        Fix::Explained(at, what) => {
            let unresolved = &mut ability(sheet, at)?.unresolved;
            let before = unresolved.len();
            unresolved.retain(|u| !u.what.starts_with(what));
            if unresolved.len() == before {
                return Err(format!("nothing unresolved about {what} in {at}"));
            }
        }
        other => super::pace::apply(sheet, other)?,
    }
    Ok(())
}
