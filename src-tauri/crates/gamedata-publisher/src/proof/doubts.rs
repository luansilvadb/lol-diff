//! What the reading is unsure of: what it gave up on and what a sheet says it read by
//! approximation. Told to whoever asks and listed when new; the second never studies a sheet.

use std::collections::BTreeMap;

use serde_json::Value;

use super::{prove, Base, Code, Finding, Kind};
use crate::problems::without_numbers;

/// The `review` lines of a sheet.
pub(super) fn lines(sheet: &Value) -> impl Iterator<Item = &str> {
    sheet.get("review").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str)
}

pub(super) fn finding(at: impl Into<String>, what: impl Into<String>) -> Finding {
    Finding::new(Code::Review, at, what).weighed(false)
}

// Each note under what tells it from another: the numbers in a note of approximation move with
// the patches and read nothing newly.
fn notes(base: &Base, kind: Kind, id: &str) -> BTreeMap<String, String> {
    let found = prove(base, kind, id).into_iter().filter(|f| matches!(f.code, Code::Unread | Code::Review));
    let keyed = found.map(|finding| {
        let line = format!("{}: {}", finding.at, finding.what);
        let key = if finding.code == Code::Review { without_numbers(&line) } else { line.clone() };
        (key, line)
    });
    keyed.collect()
}

/// What the reading is unsure of now and was not in the published sheets, the slight doubts too,
/// of the records `wanted`.
pub fn newly_unread(candidate: &Base, published: &Base, wanted: &dyn Fn(Kind, &str) -> bool) -> Vec<String> {
    let mut all = Vec::new();
    for kind in Kind::ALL {
        for (id, name) in candidate.ids(kind).into_iter().filter(|(id, _)| wanted(kind, id)) {
            let before = notes(published, kind, &id);
            let new = notes(candidate, kind, &id).into_iter().filter(|(key, _)| !before.contains_key(key));
            all.extend(new.map(|(_, line)| format!("{} {name}: {line}", kind.name())));
        }
    }
    all
}
