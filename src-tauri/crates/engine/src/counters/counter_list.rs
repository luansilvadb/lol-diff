//! Who is known to beat whom: the curated lists or the player's own.

use crate::knowledge::curated_counters;
use crate::{EngineError, Overrides};

/// Champions known to beat `id`; the player's own list replaces the curated one. `overrides`
/// is None when the request holds null for them, which has no lists to look into.
pub fn counter_list<'a>(id: &str, overrides: Option<&'a Overrides>) -> Result<Vec<Option<&'a str>>, EngineError> {
    let overrides = overrides.ok_or(EngineError::MissingValue("overrides"))?;
    Ok(match overrides.get(id).and_then(Option::as_ref) {
        Some(own) => own.iter().map(Option::as_deref).collect(),
        None => curated_counters(id).unwrap_or_default().iter().map(|&counter| Some(counter)).collect(),
    })
}

pub(super) fn lists(list: &[Option<&str>], id: &str) -> bool {
    list.contains(&Some(id))
}
