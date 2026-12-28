//! What a value's own bounds, the ultimate's rank or the whole cooldown say about what was read,
//! and how long an ability goes on while the champion keeps fighting.

use gamedata::gear::{Refund, Refunded};
use gamedata::kit::{Boost, BoostStat, Charge, Formula, Hit, Mechanic, Scope, Spared, Stat, StatRef, When};

use super::find::Sheet;
use super::fixes::{ability, hits};
use super::mechanics::Taken;
use super::piece::{Fix, Num, Piece};
use super::tune::by_level;
use crate::formula::algebra;

fn charge<'a>(sheet: &'a mut Sheet, at: &'static str) -> Result<&'a mut Charge, String> {
    ability(sheet, at)?.charge.as_mut().ok_or_else(|| format!("{at} is not held"))
}

// The first ranks of a formula, as many as the ultimate has.
fn cut(mut formula: Formula, ranks: usize) -> Formula {
    formula.terms.iter_mut().filter(|t| t.coef.len() > 1).for_each(|t| t.coef.truncate(ranks));
    formula
}

pub fn apply(sheet: &mut Sheet, fix: Fix) -> Result<(), String> {
    match fix {
        Fix::LastsBy(at, kind, name) => {
            let seconds = sheet.formula(at, name)?;
            let found = ability(sheet, at)?;
            let controls: Vec<_> = found.controls.iter_mut().filter(|c| c.kind == kind).collect();
            if controls.is_empty() {
                return Err(format!("no {kind:?} in {at}"));
            }
            controls.into_iter().for_each(|c| c.duration = seconds.clone());
            let what = format!("control {kind:?}");
            found.unresolved.retain(|u| u.what != what);
        }
        Fix::Bounded { at, value, least, most } => {
            let bound = |name: Option<&'static str>| match name {
                Some(name) => {
                    let found = algebra::by_rank(&sheet.formula(at, name)?);
                    found.ok_or_else(|| format!("{name} of {at} is not a plain number"))
                }
                None => Ok(Vec::new()),
            };
            let (least, most) = (bound(least)?, bound(most)?);
            for found in hits(sheet, at, value)? {
                found.formula = algebra::bounded(std::mem::take(&mut found.formula), least.clone(), most.clone());
            }
        }
        Fix::FollowsUltimate(at) => {
            let ranks = usize::from(ability(sheet, "R")?.ranks);
            let found = ability(sheet, at)?;
            for hit in &mut found.hits {
                hit.formula = by_level(cut(std::mem::take(&mut hit.formula), ranks));
            }
            found.ranks = 1;
            // The wait falls with the rank too.
            let first = found.cooldown.first().copied().filter(|wait| *wait > 0.0);
            let shares: Vec<f64> = first.map_or_else(Vec::new, |first| found.cooldown.iter().map(|w| w / first).collect());
            if shares.iter().any(|share| (share - 1.0).abs() > 1.0e-9) {
                found.cooldown_share_by_level = super::tune::over_levels(&shares, ranks);
            }
            found.cooldown.truncate(1);
        }
        Fix::HealthBecomes { at, to, per } => {
            let each = 1.0 / sheet.number(per)?.max(1.0);
            let health = StatRef { stat: Stat::Health, scope: Scope::Bonus, target: false };
            let boost = |stat: BoostStat, share: f64| Boost {
                stat,
                amount: algebra::stat(health, vec![share]),
                duration: None,
                ally: false,
                conditional: false,
            };
            ability(sheet, at)?.boosts.extend([boost(to, each), boost(BoostStat::Health, -1.0)]);
        }
        Fix::RefundOfWhole { at, on, share } => {
            let share = algebra::scale(sheet.formula(at, share)?, 0.01);
            let found = ability(sheet, at)?;
            let seconds = algebra::mul(share, algebra::per_rank(found.cooldown.clone()));
            found.unresolved.retain(|u| !u.what.starts_with("refund "));
            let refund = Refund { what: Refunded::Itself, seconds: Some(seconds), share: None };
            found.refunds.push(gamedata::kit::CooldownRefund { on, refund });
        }
        Fix::TimesByUltimate { at, value, share } => {
            let ranks = usize::from(ability(sheet, "R")?.ranks);
            let share = algebra::scale(by_level(cut(sheet.formula("R", share)?, ranks)), 0.01);
            for found in hits(sheet, at, value)? {
                found.formula = algebra::mul(std::mem::take(&mut found.formula), share.clone());
            }
        }
        Fix::LetGo(at) => ability(sheet, at)?.charge = None,
        Fix::LifeSteal(at, share) => {
            let share = sheet.number(share)?;
            ability(sheet, at)?.life_steal = Some(share);
        }
        Fix::FurtherHeals(at, share) => {
            let share = sheet.number(share)?;
            ability(sheet, at)?.heal_further = Some(share);
        }
        Fix::HealsOffDealt(at) => ability(sheet, at)?.heals_off_dealt = true,
        Fix::Banks(at) => ability(sheet, at)?.banks = true,
        Fix::ChargeAmplifies(at, share) => {
            let share = sheet.number(share)?;
            charge(sheet, at)?.amplifies = Some(share);
        }
        Fix::ChargedIn(at, seconds) => {
            let whole = sheet.number(seconds)?;
            let cast = ability(sheet, at)?.cast_time;
            charge(sheet, at)?.seconds = algebra::round(whole - cast);
        }
        Fix::Below(at, name, share) => {
            let share = sheet.number(share)?;
            hits(sheet, at, name)?.into_iter().for_each(|h| (h.when, h.below) = (When::IfCondition, Some(share)));
        }
        Fix::Spares { at, share, after, seconds } => {
            let spared = Spared { share: sheet.formula(at, share)?, after, seconds: sheet.number(seconds)? };
            ability(sheet, at)?.health_cost.as_mut().ok_or("it costs no health")?.spared = Some(spared);
        }
        Fix::FillsUp { at, whole, per_second } => {
            let whole = sheet.number(Num::Of(at, whole))?;
            let gained = algebra::by_rank(&sheet.formula(at, per_second)?).ok_or("no plain gain")?;
            let found = ability(sheet, at)?;
            let seconds = |gain: &f64| (whole / gain.max(f64::EPSILON) * 100.0).round() / 100.0;
            found.cooldown = gained.iter().take(usize::from(found.ranks)).map(seconds).collect();
            found.unresolved.retain(|u| u.what != "cooldown");
        }
        Fix::ForEachMissing { at, value, each } => {
            let each = sheet.number(Num::Of(at, each))?.max(f64::EPSILON);
            let missing = StatRef { stat: Stat::MissingHealthFraction, scope: Scope::Total, target: false };
            let times = algebra::stat(missing, vec![1.0 / each]);
            for found in hits(sheet, at, value)? {
                found.formula = algebra::mul(std::mem::take(&mut found.formula), times.clone());
            }
        }
        Fix::CastTwice(at) => {
            let found = ability(sheet, at)?;
            let again: Vec<_> = found.hits.iter().filter(|h| h.when == When::Always).cloned().collect();
            found.hits.extend(again.into_iter().map(|h| Hit { when: When::IfCondition, ..h }));
        }
        // Said out loud: a correction nobody applies looks like one that was made.
        other => return Err(format!("{other:?} is applied nowhere")),
    }
    Ok(())
}

pub fn build(sheet: &mut Sheet, taken: &mut Taken, piece: Piece) -> Result<Mechanic, String> {
    Ok(match piece {
        Piece::Extends { slot, on, seconds } => {
            Mechanic::Extends { slot, on: on.to_vec(), seconds: sheet.formula(seconds.0, seconds.1)? }
        }
        other => super::beside::build(sheet, taken, other)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_as_many_ranks_as_the_ultimate_has() {
        let by_rank = algebra::per_rank(vec![5.0, 30.0, 55.0, 80.0, 105.0]);
        assert_eq!(algebra::by_rank(&cut(by_rank, 4)), Some(vec![5.0, 30.0, 55.0, 80.0]));
    }
}
