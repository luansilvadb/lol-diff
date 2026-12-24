//! What one run leaves for the next, in `robot/` of the site.

mod held;
mod icons;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub use held::{HeldBuild, Hold};
pub use icons::{stored_icon, IconCache};

use crate::fingerprint::Fingerprint;
use crate::limits::WARNING_GAP;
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
    /// After a rollback nothing is published without `approve`: the sources most likely still
    /// hold what was withdrawn.
    pub pinned: bool,
    /// Contents the owner went back from.
    pub rolled_back: Vec<String>,
    /// When a run last failed for each problem (`Hold::digest`), while that still matters.
    pub warned_at: BTreeMap<String, u64>,
}

impl State {
    pub fn load(site: &Site) -> Result<Self> {
        Ok(files::read_json(&site.robot("state.json"))?.unwrap_or_default())
    }

    pub fn save(&self, site: &Site) -> Result<()> {
        files::write_json(&site.robot("state.json"), self, true).map(|_| ())
    }

    /// The hold the run at `now` has to fail for: one no run has failed for since it began,
    /// unless its problem failed one less than `WARNING_GAP` ago; then a later run does.
    pub fn warning_due(&mut self, now: u64) -> Option<&Hold> {
        let hold = self.held.as_mut().filter(|hold| !hold.warned)?;
        self.warned_at.retain(|_, at| now.saturating_sub(*at) < WARNING_GAP.as_secs());
        if self.warned_at.contains_key(&hold.digest) {
            return None;
        }
        self.warned_at.insert(hold.digest.clone(), now);
        hold.warned = true;
        Some(hold)
    }
}
