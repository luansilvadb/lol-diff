//! Meraki's files are read entry by entry. It is a community source that now and then lists a
//! champion or item in another shape, and one such entry must not stop the whole database. Many
//! of them mean the file itself changed or broke: a database built from the rest would look
//! complete and not be.

use std::collections::HashMap;

use gamedata::OrderedMap;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::value::RawValue;

use crate::{Error, Result};

/// Share of one file's entries that may be left out. The files hold a couple of hundred entries
/// and an odd one is a handful at most; more than one in twenty is not an oddity.
const MAX_UNREADABLE: f64 = 0.05;

/// Raw, not parsed into a `Value`: the order of the keys inside an entry is part of the input.
pub(super) type Entries = OrderedMap<Box<RawValue>>;

/// championrates.json keeps its entries under `data`.
#[derive(Deserialize)]
pub(super) struct RatesEntries {
    pub data: Entries,
}

/// The entries that read as `T`. One that does not (null, a missing or changed field) is left
/// out, so its champion or item gets what one Meraki does not list gets, and is named in
/// `warnings`. Too many of them make the file unreadable as a whole.
pub(super) fn readable<T: DeserializeOwned>(
    file: &str,
    url: &str,
    entries: Entries,
    warnings: &mut Vec<String>,
) -> Result<HashMap<String, T>> {
    let total = entries.len();
    let mut read = HashMap::with_capacity(total);
    let mut unreadable = Vec::new();
    for (name, raw) in entries {
        match serde_json::from_str(raw.get()) {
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
    let left_out = |(name, e)| format!("Meraki {file}: entry \"{name}\" left out: {e}");
    warnings.extend(unreadable.into_iter().map(left_out));
    Ok(read)
}
