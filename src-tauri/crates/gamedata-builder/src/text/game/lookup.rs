//! Names of an item record: its data values, effect amounts and stats.

use serde_json::Value as Json;

use super::hash::names;
use crate::model::GameItem;

pub(super) fn data(record: &GameItem, name: &str) -> Option<f64> {
    record.data_values.iter().find(|value| names(&value.name, name) || names(name, &value.name)).map(|v| v.value)
}

/// "Effect3Amount" is the third number of `mEffectAmount`.
pub(super) fn effect(record: &GameItem, name: &str) -> Option<f64> {
    let lower = name.to_ascii_lowercase();
    let number: usize = lower.strip_prefix("effect")?.strip_suffix("amount")?.parse().ok()?;
    record.effect_amount.get(number.checked_sub(1)?).copied()
}

/// A stat of the record, which the files write with or without the leading "m".
pub(super) fn attribute(record: &GameItem, name: &str) -> Option<f64> {
    let prefixed = format!("m{name}");
    let found = record.attributes.iter().find(|(key, _)| key.eq_ignore_ascii_case(name) || key.eq_ignore_ascii_case(&prefixed));
    found.and_then(|(_, value)| value.as_f64())
}

/// A formula or split text by the name a text or another formula gives it.
pub(super) fn entry<'a>(map: &'a serde_json::Map<String, Json>, name: &str) -> Option<&'a Json> {
    map.iter().find(|(key, _)| names(key, name) || names(name, key)).map(|(_, value)| value)
}
