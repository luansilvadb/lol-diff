//! The "outdated" mark next to the patch. It only appears when newer data is known to exist or
//! the robot that checks for it is known to have stopped: being offline alone shows nothing.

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

fn outdated(release: u32, seen: &Seen, failure: Option<&str>) -> Option<Outdated> {
    match (failure, &seen.index.held) {
        (Some(error), _) if seen.index.release > release => {
            Some(Outdated::Download { patch: seen.index.patch.clone(), error: error.to_string() })
        }
        (_, Some(held)) => Some(Outdated::Held { patch: held.patch.clone() }),
        _ => stopped(seen).then_some(Outdated::Stale),
    }
}

/// `failure` is the error of the last look, if it failed.
pub fn status(active: Option<&Base>, seen: Option<&Seen>, failure: Option<&str>) -> Status {
    let release = active.map(Base::release);
    Status {
        patch: active.map(|base| base.patch().to_string()),
        release,
        outdated: seen.and_then(|seen| outdated(release.unwrap_or(0), seen, failure)),
    }
}
