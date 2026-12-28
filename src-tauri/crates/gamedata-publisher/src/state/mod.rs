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
use crate::limits::KEPT_RELEASES;
use crate::site::Site;
use crate::{files, Error, Result};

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
    /// The builder that read each release the site keeps, by its number. The fingerprint does not
    /// tell it: it moves with a build that is held and is forgotten with a source that does not read.
    pub readers: BTreeMap<u32, String>,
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
    /// without knowing of it nothing runs. The first run of a format starts from the state of the
    /// one before.
    pub fn load(site: &Site, warnings: &mut Vec<String>) -> Result<Self> {
        let own = site.robot("state.json");
        if own.try_exists().map_err(Error::io(&own))? {
            return recover::load(&own, warnings);
        }
        recover::load(&site.former().robot("state.json"), warnings).map(Self::carried_over)
    }

    // Of the state of another format, only what does not speak of its files: the lock of a
    // rollback, what was already told and since when the sources are out.
    fn carried_over(self) -> Self {
        let Self { outage, pinned, rolled_back, warned_at, sheets_told, .. } = self;
        Self { outage, pinned, rolled_back, warned_at, sheets_told, ..Self::default() }
    }

    pub fn save(&self, site: &Site) -> Result<()> {
        files::write_json(&site.robot("state.json"), self, true).map(|_| ())
    }

    /// `builder` has read the files of `release`; None where who did is not known.
    pub fn read_by(&mut self, release: u32, builder: Option<String>) {
        match builder {
            Some(builder) => self.readers.insert(release, builder),
            None => self.readers.remove(&release),
        };
        self.readers.retain(|known, _| *known + KEPT_RELEASES as u32 > release);
    }

    /// For a state from before the readers were kept: with nothing held, what was judged last is
    /// the published `release`. Otherwise it cannot be told until the next publication.
    pub fn recall_reader(&mut self, release: u32) {
        if !self.readers.contains_key(&release) && self.held.is_none() && !self.pinned {
            let judged = self.fingerprint.as_ref().map(|judged| judged.builder.clone());
            self.read_by(release, judged);
        }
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
