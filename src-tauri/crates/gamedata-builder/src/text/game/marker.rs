//! What stands between the `@` of a text: a name, maybe times a factor ("Ratio*100"), and maybe a
//! melee and a ranged side ("MeleeValue|RangedValue", which `template` writes).

use serde_json::Value as Json;

use super::amount::{Amount, Span, Value};
use super::{calc, lookup, Unsolved};
use crate::model::GameItem;

// A split text may name another; not a loop.
const DEEPEST: u8 = 4;

fn side(record: &GameItem, marker: &str, depth: u8) -> Result<Value, Unsolved> {
    let (name, factor) = match marker.split_once('*') {
        Some((name, factor)) => {
            (name, factor.parse::<f64>().map_err(|_| Unsolved::Other(format!("unreadable factor in {marker}")))?)
        }
        None => (marker, 1.0),
    };
    Ok(named(record, name, depth)?.map(|amount| amount.scaled(Span::fixed(factor))))
}

// The two results of a split text are markers themselves ("@BonusASMelee@").
fn split(record: &GameItem, node: &Json, depth: u8) -> Result<Value, Unsolved> {
    let result = |key: &str| {
        let text = node.get(key).and_then(Json::as_str);
        let inner = text.and_then(|text| text.strip_prefix('@')?.strip_suffix('@'));
        let inner = inner.ok_or_else(|| Unsolved::Other(format!("a split text without a plain {key}")))?;
        side(record, inner, depth + 1)
    };
    let (melee, ranged) = (result("MeleeResult")?, result("RangedResult")?);
    Ok(Value::split(melee.melee, ranged.ranged().clone()))
}

fn named(record: &GameItem, name: &str, depth: u8) -> Result<Value, Unsolved> {
    if let Some(node) = lookup::entry(&record.string_calculations, name) {
        if depth >= DEEPEST {
            return Err(Unsolved::Other(format!("{name} refers to itself")));
        }
        return split(record, node, depth);
    }
    if let Some(number) = lookup::data(record, name) {
        return Ok(Value::one(Amount::number(number)));
    }
    if lookup::entry(&record.calculations, name).is_some() {
        return calc::named(record, name, 0);
    }
    let number = lookup::effect(record, name).or_else(|| lookup::attribute(record, name));
    number.map(|n| Value::one(Amount::number(n))).ok_or_else(|| Unsolved::Other(format!("no value named {name}")))
}

/// The value of a marker, given without its `@`.
pub(super) fn value(record: &GameItem, marker: &str) -> Result<Value, Unsolved> {
    match marker.split_once('|') {
        Some((melee, ranged)) => {
            let (melee, ranged) = (side(record, melee, 0)?, side(record, ranged, 0)?);
            Ok(Value::split(melee.melee, ranged.ranged().clone()))
        }
        None => side(record, marker, 0),
    }
}
