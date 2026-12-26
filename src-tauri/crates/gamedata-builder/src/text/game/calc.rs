//! A whole formula as a value for melee and ranged owners.

use gamedata_kits::node::kind;
use serde_json::Value as Json;

use super::amount::{Amount, Span, Value};
use super::lookup;
use super::parts::{self, text};
use super::Unsolved;
use crate::model::GameItem;

/// Formulas may build on one another; a loop must not run forever.
const DEEPEST: u8 = 8;

pub(super) fn named(record: &GameItem, name: &str, depth: u8) -> Result<Value, Unsolved> {
    let node = lookup::entry(&record.calculations, name).ok_or_else(|| Unsolved::Other(format!("no value named {name}")))?;
    if depth >= DEEPEST {
        return Err(Unsolved::Other(format!("{name} refers to itself")));
    }
    calculation(record, node, depth + 1)
}

fn multiplier(record: &GameItem, node: &Json, key: &str) -> Result<Option<Span>, Unsolved> {
    let Some(part) = node.get(key) else { return Ok(None) };
    let factor = parts::part(record, part)?.constant();
    factor.map(Some).ok_or_else(|| Unsolved::Other(format!("a {key} that scales")))
}

fn multiplied(amount: Amount, by: Option<Span>) -> Amount {
    match by {
        Some(by) => amount.scaled(by),
        None => amount,
    }
}

// The values are fractions when the formula says to show them as a percentage.
fn shown(value: Value, node: &Json) -> Value {
    if node.get("mDisplayAsPercent").and_then(Json::as_bool) != Some(true) {
        return value;
    }
    value.map(|amount| Amount { percent: true, ..amount.scaled(Span::fixed(100.0)) })
}

// A formula with `mRangedMultiplier`, a hashed type, is a plain one with a smaller ranged value.
fn plain(record: &GameItem, node: &Json) -> Result<Value, Unsolved> {
    let parts = node.get("mFormulaParts").ok_or_else(|| Unsolved::Other("a formula without parts".into()))?;
    let total = multiplied(parts::sum(record, parts)?, multiplier(record, node, "mMultiplier")?);
    Ok(match multiplier(record, node, "mRangedMultiplier")? {
        Some(ranged) => Value::split(total.clone(), total.scaled(ranged)),
        None => Value::one(total),
    })
}

fn conditional(record: &GameItem, node: &Json, depth: u8) -> Result<Value, Unsolved> {
    let requirement = node.get("mConditionalCalculationRequirements").map_or("none", kind);
    if requirement != "IsRangedCastRequirement" {
        return Err(Unsolved::Other(format!("a formula that depends on {requirement}")));
    }
    let melee = named(record, text(node, "mDefaultGameCalculation")?, depth)?;
    let ranged = named(record, text(node, "mConditionalGameCalculation")?, depth)?;
    Ok(Value::split(melee.melee, ranged.ranged().clone()))
}

fn calculation(record: &GameItem, node: &Json, depth: u8) -> Result<Value, Unsolved> {
    let value = match kind(node) {
        "GameCalculation" | "{e9a3c91d}" => plain(record, node)?,
        "GameCalculationModified" => {
            let base = named(record, text(node, "mModifiedGameCalculation")?, depth)?;
            let by = multiplier(record, node, "mMultiplier")?;
            base.map(|amount| multiplied(amount, by))
        }
        "GameCalculationConditional" => conditional(record, node, depth)?,
        // Another name for a formula.
        "{f3cbe7b2}" => named(record, text(node, "mSpellCalculationKey")?, depth)?,
        other => return Err(Unsolved::UnknownType(format!("formula type {other}"))),
    };
    Ok(shown(value, node))
}
