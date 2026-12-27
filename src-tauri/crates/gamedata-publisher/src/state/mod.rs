//! What one run leaves for the next, in `robot/` of the site.

mod held;
mod icons;
mod recover;
mod table;
mod warning;

use std::collections::{BTreeMap, BTreeSet};

use gamedata::cdn::codes;
use serde::{Deserialize, Serialize};

pub use held::{Episode, HeldBuild, Hold};
pub use icons::{stored_icon, IconCache};
pub use table::TableMemory;

use crate::fingerprint::Fingerprint;
use crate::site::Site;
use crate::{files, Result};

/// A source that could not be reached, since when.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outage {
    pub since: u64,
    /// A run has already failed because of it.
    pub reported: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct State {
    /// Of the sources last judged.
    pub fingerprint: Option<Fingerprint>,
    /// When the index last said the robot ran.
    pub checked_at: Option<u64>,
    pub outage: Option<Outage>,
    pub held: Option<Hold>,
    /// An episode whose hold for a source that did not read ended before what was held earlier
    /// could be judged again: the next hold goes on with it.
    pub suspended: Option<Episode>,
    /// After a rollback nothing is published without `approve`: the sources most likely still
    /// hold what was withdrawn.
    pub pinned: bool,
    /// Contents the owner went back from.
    pub rolled_back: Vec<String>,
    /// The table of usual builds last worked out.
    pub table: Option<TableMemory>,
    /// When a run last failed for each problem, while that still matters.
    pub warned_at: BTreeMap<String, u64>,
    /// What the proof of the sheets found wrong and a run has already failed for.
    pub sheets_told: BTreeSet<String>,
}

impl State {
    /// What does not read is started over (`warnings` says so), except the lock of a rollback:
    /// without knowing of it nothing runs.
    pub fn load(site: &Site, warnings: &mut Vec<String>) -> Result<Self> {
        recover::load(&site.robot("state.json"), warnings)
    }

    pub fn save(&self, site: &Site) -> Result<()> {
        files::write_json(&site.robot("state.json"), self, true).map(|_| ())
    }

    /// Nothing is held any more.
    pub fn settle(&mut self) {
        self.held = None;
        self.suspended = None;
        self.pinned = false;
    }

    /// Ends the hold for a source that does not read, when `read` says that file has been read
    /// again: the run may still get no further, for another reason.
    pub fn end_source_hold(&mut self, read: impl FnOnce(Option<&str>) -> bool) {
        let source = |code: &str| code == codes::SOURCE_UNREADABLE;
        let ended = self.held.take_if(|hold| {
            hold.reasons.iter().any(|reason| source(&reason.code)) && read(hold.broken_source.as_deref())
        });
        let Some(episode) = ended.map(|hold| hold.episode) else { return };
        if episode.announced.iter().any(|(code, _)| !source(code)) {
            self.suspended = Some(episode);
        }
    }
}
