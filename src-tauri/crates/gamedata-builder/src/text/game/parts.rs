//! One part of a formula as an amount. A part that depends on what happens in the match, or that
//! this code does not know, leaves the formula unsolved: no number is made up.

use serde_json::Value as Json;

use super::amount::{Amount, Scope, Span, Stat};
use super::levels::{breakpoints, interpolation};
use super::lookup;
use super::Unsolved;
use crate::model::GameItem;

pub(super) fn kind(node: &Json) -> &str {
    node.get("__type").and_then(Json::as_str).unwrap_or("untyped")
}

fn field<'a>(node: &'a Json, key: &str) -> Result<&'a Json, Unsolved> {
    node.get(key).ok_or_else(|| Unsolved::Other(format!("{} without {key}", kind(node))))
}

fn number(node: &Json, key: &str) -> Result<f64, Unsolved> {
    field(node, key)?.as_f64().ok_or_else(|| Unsolved::Other(format!("{key} of {} is not a number", kind(node))))
}

pub(super) fn text<'a>(node: &'a Json, key: &str) -> Result<&'a str, Unsolved> {
    field(node, key)?.as_str().ok_or_else(|| Unsolved::Other(format!("{key} of {} is not a name", kind(node))))
}

fn data(record: &GameItem, node: &Json) -> Result<f64, Unsolved> {
    let name = text(node, "mDataValue")?;
    lookup::data(record, name).ok_or_else(|| Unsolved::Other(format!("no data value {name}")))
}

// The game leaves out what is 0: ability power and the whole stat. Only ids seen in item texts.
fn stat_term(node: &Json, ratio: Span) -> Result<Amount, Unsolved> {
    let id = node.get("mStat").and_then(Json::as_u64).unwrap_or(0);
    let stat = match id {
        0 => Stat::AbilityPower,
        1 => Stat::Armor,
        2 => Stat::AttackDamage,
        6 => Stat::MagicResist,
        8 => Stat::CritChance,
        12 => Stat::Health,
        29 => Stat::Lethality,
        _ => return Err(Unsolved::UnknownType(format!("stat {id}"))),
    };
    Ok(Amount::term(stat, scope(node)?, ratio))
}

fn scope(node: &Json) -> Result<Scope, Unsolved> {
    match node.get("mStatFormula").and_then(Json::as_u64).unwrap_or(0) {
        0 => Ok(Scope::Total),
        1 => Ok(Scope::Base),
        2 => Ok(Scope::Bonus),
        other => Err(Unsolved::UnknownType(format!("stat formula {other}"))),
    }
}

pub(super) fn sum(record: &GameItem, nodes: &Json) -> Result<Amount, Unsolved> {
    let parts = nodes.as_array().ok_or_else(|| Unsolved::Other("formula parts that are not a list".into()))?;
    parts.iter().try_fold(Amount::number(0.0), |total, node| Ok(total.plus(part(record, node)?)))
}

fn clamp(record: &GameItem, node: &Json) -> Result<Amount, Unsolved> {
    let total = sum(record, field(node, "mSubparts")?)?;
    let Some(span) = total.constant() else { return Err(Unsolved::Other("a limit on a value that scales".into())) };
    let floor = node.get("mFloor").and_then(Json::as_f64).unwrap_or(f64::NEG_INFINITY);
    let ceiling = node.get("mCeiling").and_then(Json::as_f64).unwrap_or(f64::INFINITY);
    let limit = |n: f64| n.max(floor).min(ceiling);
    Ok(Amount::flat(Span { from: limit(span.from), to: limit(span.to) }))
}

pub(super) fn part(record: &GameItem, node: &Json) -> Result<Amount, Unsolved> {
    Ok(match kind(node) {
        "NumberCalculationPart" => Amount::number(number(node, "mNumber")?),
        "NamedDataValueCalculationPart" => Amount::number(data(record, node)?),
        "StatByNamedDataValueCalculationPart" => stat_term(node, Span::fixed(data(record, node)?))?,
        "StatByCoefficientCalculationPart" => stat_term(node, Span::fixed(number(node, "mCoefficient")?))?,
        "StatBySubPartCalculationPart" => {
            let ratio = part(record, field(node, "mSubpart")?)?.constant();
            stat_term(node, ratio.ok_or_else(|| Unsolved::Other("a ratio that scales".into()))?)?
        }
        "AbilityResourceByCoefficientCalculationPart" => {
            Amount::term(Stat::Mana, scope(node)?, Span::fixed(number(node, "mCoefficient")?))
        }
        "ByCharLevelBreakpointsCalculationPart" => Amount::flat(breakpoints(node)),
        "ByCharLevelInterpolationCalculationPart" => Amount::flat(interpolation(node)),
        "ProductOfSubPartsCalculationPart" => {
            let (first, second) = (part(record, field(node, "mPart1")?)?, part(record, field(node, "mPart2")?)?);
            first.times(second).ok_or_else(|| Unsolved::Other("a product of two values that scale".into()))?
        }
        "SumOfSubPartsCalculationPart" => sum(record, field(node, "mSubparts")?)?,
        "ClampSubPartsCalculationPart" => clamp(record, node)?,
        match_only @ ("ByItemEpicnessCountCalculationPart"
        | "BuffCounterByCoefficientCalculationPart"
        | "BuffCounterByNamedDataValueCalculationPart") => {
            return Err(Unsolved::Other(format!("{match_only} counts something in the match")))
        }
        other => return Err(Unsolved::UnknownType(format!("formula part {other}"))),
    })
}
