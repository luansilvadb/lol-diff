//! Community files are read entry by entry. Now and then one champion or item comes in another
//! shape, and it must not stop the whole database. Many of them mean the source itself changed or
//! broke: a database built from the rest would look complete and not be.

use std::collections::HashMap;

use gamedata::OrderedMap;
use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

use crate::{Error, Result};

/// Share of one source's entries that may be left out. A source holds a couple of hundred entries
/// and an odd one is a handful at most; more than one in twenty is not an oddity.
const MAX_UNREADABLE: f64 = 0.05;

/// Raw, not parsed into a `Value`: the order of the keys inside an entry is part of the input.
pub(super) type Entries = OrderedMap<Box<RawValue>>;

/// The entries of one file that read as `T`; see `keep_readable`.
pub(super) fn readable<T: DeserializeOwned>(
    label: &str,
    url: &str,
    entries: Entries,
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, T>> {
    let parsed = entries.into_iter().map(|(name, raw)| (name, serde_json::from_str(raw.get())));
    keep_readable(label, url, parsed, warnings)
}

/// The entries that read. One that does not (null, a missing or changed field) is left out, so its
/// champion or item gets what one the source does not list gets, and is named in `warnings`. Too
/// many of them make the source unreadable as a whole.
pub(super) fn keep_readable<T>(
    label: &str,
    url: &str,
    parsed: impl Iterator<Item = (String, serde_json::Result<T>)>,
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, T>> {
    let mut total = 0;
    let mut read = HashMap::new();
    let mut unreadable = Vec::new();
    for (name, entry) in parsed {
        total += 1;
        match entry {
            Ok(entry) => {
                read.insert(name, entry);
            }
            Err(e) => unreadable.push((name, e)),
        }
    }
    if unreadable.len() as f64 > total as f64 * MAX_UNREADABLE {
        if let Some((name, e)) = unreadable.first() {
            let reason = format!("{} of {total} entries do not read, such as \"{name}\": {e}", unreadable.len());
            return Err(Error::Shape { url: url.to_string(), reason });
        }
    }
    let left_out = |(name, e)| format!("{label}: entry \"{name}\" left out: {e}");
    warnings.extend(unreadable.into_iter().map(left_out));
    Ok(read)
}
