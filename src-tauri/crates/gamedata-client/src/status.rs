//! The "outdated" mark next to the patch. It only appears when newer data is known to exist (the
//! site said so, or it is on disk and cannot be shown) or the robot that checks for it is known to
//! have stopped: being offline alone shows nothing.

use std::time::SystemTime;

use gamedata::cdn::Index;
use serde::Serialize;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::Base;

/// The robot writes `checkedAt` about once a day.
const STOPPED_AFTER: time::Duration = time::Duration::days(3);

/// The last index that could be read, and when. Staleness is judged by what it said at that
/// moment, so staying offline afterwards does not make it old.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub index: Index,
    pub at: SystemTime,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    /// Of the active base; null when there is none.
    pub patch: Option<String>,
    pub release: Option<u32>,
    pub outdated: Option<Outdated>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub enum Outdated {
    /// A newer release exists and could not be installed.
    Download { patch: String, error: String },
    /// The robot holds newer data back.
    Held { patch: String },
    /// The robot stopped checking.
    Stale,
}

fn stopped(seen: &Seen) -> bool {
    let checked = OffsetDateTime::parse(&seen.index.checked_at, &Rfc3339);
    checked.is_ok_and(|checked| OffsetDateTime::from(seen.at) - checked > STOPPED_AFTER)
}

/// The patch of the newest release known of beyond `release`.
fn newer<'a>(release: u32, newest: Option<&'a Base>, seen: Option<&'a Seen>) -> Option<&'a str> {
    let published = seen.map(|seen| (seen.index.release, seen.index.patch.as_str()));
    let on_disk = newest.map(|base| (base.release(), base.patch()));
    let known = published.into_iter().chain(on_disk).filter(|(known, _)| *known > release);
    known.max_by_key(|(known, _)| *known).map(|(_, patch)| patch)
}

fn outdated(release: u32, newest: Option<&Base>, seen: Option<&Seen>, failure: Option<&str>) -> Option<Outdated> {
    if let (Some(error), Some(patch)) = (failure, newer(release, newest, seen)) {
        return Some(Outdated::Download { patch: patch.to_string(), error: error.to_string() });
    }
    let seen = seen?;
    match &seen.index.held {
        Some(held) => Some(Outdated::Held { patch: held.patch.clone() }),
        None => stopped(seen).then_some(Outdated::Stale),
    }
}

/// `active` is the base on screen and `newest` the newest one on this PC, which differ while that
/// one is damaged. `failure` is the error of the last look or repair, if it failed.
pub fn status(active: Option<&Base>, newest: Option<&Base>, seen: Option<&Seen>, failure: Option<&str>) -> Status {
    let release = active.map(Base::release);
    Status {
        patch: active.map(|base| base.patch().to_string()),
        release,
        outdated: outdated(release.unwrap_or(0), newest, seen, failure),
    }
}
