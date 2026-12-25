//! One part of a formula. A part this code does not know leaves the formula unresolved.

use gamedata::kit::{Factor, Formula, Stat};
use serde_json::Value as Json;

use super::context::Context;
use super::level_parts::by_level;
use super::{algebra, calc, stats};

pub fn kind(node: &Json) -> &str {
    node.get("__type").and_then(Json::as_str).unwrap_or("untyped")
}

pub fn field<'a>(node: &'a Json, key: &str) -> Result<&'a Json, String> {
    node.get(key).ok_or_else(|| format!("{} without {key}", kind(node)))
}

pub fn text<'a>(node: &'a Json, key: &str) -> Result<&'a str, String> {
    field(node, key)?.as_str().ok_or_else(|| format!("{key} of {} is not a name", kind(node)))
}

fn number(node: &Json, key: &str) -> Result<f64, String> {
    field(node, key)?.as_f64().ok_or_else(|| format!("{key} of {} is not a number", kind(node)))
}

pub fn data(ctx: &Context, name: &str) -> Result<Formula, String> {
    ctx.data(name).ok_or_else(|| format!("no data value {name}"))
}

pub fn sum(ctx: &Context, nodes: &Json, depth: u8) -> Result<Formula, String> {
    let parts = nodes.as_array().ok_or("formula parts that are not a list")?;
    parts.iter().try_fold(Formula::default(), |total, node| Ok(algebra::add(total, part(ctx, node, depth)?)))
}

fn stacks(node: &Json) -> Result<Formula, String> {
    Ok(algebra::factor(Factor::Stacks(text(node, "mBuffName")?.to_string())))
}

fn times(ctx: &Context, node: &Json, first: &str, second: &str, depth: u8) -> Result<Formula, String> {
    let first = part(ctx, field(node, first)?, depth)?;
    Ok(algebra::mul(first, part(ctx, field(node, second)?, depth)?))
}

// The resource of the game's mana formulas; the file marks energy with 1, which no formula uses.
fn resource(node: &Json) -> Result<Formula, String> {
    let mut mana = stats::unit(&Json::Object(Default::default()))?;
    let scope = stats::unit(node)?.terms.first().and_then(|t| match t.factors.first() {
        Some(Factor::Stat(stat)) => Some(stat.scope),
        _ => None,
    });
    for factor in mana.terms.iter_mut().flat_map(|t| &mut t.factors) {
        if let Factor::Stat(stat) = factor {
            stat.stat = Stat::Mana;
            stat.scope = scope.unwrap_or_default();
        }
    }
    Ok(mana)
}

pub fn part(ctx: &Context, node: &Json, depth: u8) -> Result<Formula, String> {
    Ok(match kind(node) {
        "NumberCalculationPart" => algebra::constant(number(node, "mNumber")?),
        "NamedDataValueCalculationPart" => data(ctx, text(node, "mDataValue")?)?,
        "StatByNamedDataValueCalculationPart" => {
            algebra::mul(stats::unit(node)?, data(ctx, text(node, "mDataValue")?)?)
        }
        "StatByCoefficientCalculationPart" => {
            // The game leaves out a coefficient of 1.
            let coefficient = node.get("mCoefficient").and_then(Json::as_f64).unwrap_or(1.0);
            algebra::scale(stats::unit(node)?, coefficient)
        }
        "StatBySubPartCalculationPart" => algebra::mul(stats::unit(node)?, part(ctx, field(node, "mSubpart")?, depth)?),
        "AbilityResourceByCoefficientCalculationPart" => algebra::scale(resource(node)?, number(node, "mCoefficient")?),
        "SumOfSubPartsCalculationPart" => sum(ctx, field(node, "mSubparts")?, depth)?,
        "ProductOfSubPartsCalculationPart" => times(ctx, node, "mPart1", "mPart2", depth)?,
        "ClampSubPartsCalculationPart" => {
            let limit = |key: &str| node.get(key).and_then(Json::as_f64).map(algebra::round).into_iter().collect();
            algebra::bounded(sum(ctx, field(node, "mSubparts")?, depth)?, limit("mFloor"), limit("mCeiling"))
        }
        "EffectValueCalculationPart" => {
            let n = node.get("mEffectIndex").and_then(Json::as_u64).unwrap_or(1) as usize;
            ctx.effect(n).ok_or_else(|| format!("no effect number {n}"))?
        }
        "CooldownMultiplierCalculationPart" => algebra::stat(stats::owner(Stat::CooldownMultiplier), vec![1.0]),
        "BuffCounterByCoefficientCalculationPart" => algebra::scale(stacks(node)?, number(node, "mCoefficient")?),
        "BuffCounterByNamedDataValueCalculationPart" => {
            algebra::mul(stacks(node)?, data(ctx, text(node, "mDataValue")?)?)
        }
        // A reference to another formula of the spell.
        "{f3cbe7b2}" => calc::named(ctx, text(node, "mSpellCalculationKey")?, depth)?.formula,
        other => by_level(ctx, other, node)?.ok_or_else(|| format!("unknown formula part {other}"))?,
    })
}
