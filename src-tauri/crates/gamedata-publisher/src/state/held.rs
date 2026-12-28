//! The data that is not going out, and the build of it that can be approved.

use std::time::{Duration, UNIX_EPOCH};

use gamedata::cdn::{FileEntry, Held, HeldReason};
use gamedata_builder::time::iso_millis;
use serde::{Deserialize, Serialize};

use crate::problems::Problems;
use crate::site::Site;
use crate::{files, Error, Result};

/// From the first hold until nothing is held, however often the data changes meanwhile.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Episode {
    /// When data began to be held.
    pub since: u64,
    /// The problems a run has failed for since then, or that need none.
    pub announced: Problems,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hold {
    /// Of the content of the build, which tells whether the stored one is it. Empty when nothing
    /// was built.
    pub digest: String,
    pub patch: String,
    pub reasons: Vec<HeldReason>,
    /// The same reasons as warnings tell them apart.
    pub problems: Problems,
    /// Its files are stored and `approve` may publish them.
    pub approvable: bool,
    /// The checking code that judged it; newer code looks at it again. None when not judged.
    pub checker: Option<String>,
    /// The source file that did not read, when that is why, without the numbers of its address.
    pub broken_source: Option<String>,
    #[serde(flatten)]
    pub episode: Episode,
}

impl Hold {
    /// What index.json says about it.
    pub fn public(&self) -> Held {
        let since = iso_millis(UNIX_EPOCH + Duration::from_secs(self.episode.since));
        Held { patch: self.patch.clone(), since, reasons: self.reasons.clone() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldBuild {
    pub patch: String,
    pub files: Vec<FileEntry>,
    /// Item ids `from` and `into` may name. None for a release that was published before, whose
    /// references were checked then.
    pub declared_items: Option<Vec<u32>>,
    /// Why the proof of the sheets did not run on it, for whoever approves it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unchecked: Option<String>,
    /// The builder that made it, which has read the published database once it is approved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builder: Option<String>,
}

const FILE: &str = "held.json";

impl HeldBuild {
    /// None also for one that does not read: `check` builds it again.
    pub fn load(site: &Site, warnings: &mut Vec<String>) -> Result<Option<Self>> {
        files::read_memory(&site.robot(FILE), warnings)
    }

    /// Whether one is stored, readable or not.
    pub fn stored(site: &Site) -> bool {
        site.robot(FILE).is_file()
    }

    pub fn save(&self, site: &Site) -> Result<()> {
        files::write_json(&site.robot(FILE), self, false).map(|_| ())
    }

    /// Says whether there was one.
    pub fn remove(site: &Site) -> Result<bool> {
        let there = Self::stored(site);
        if there {
            let path = site.robot(FILE);
            std::fs::remove_file(&path).map_err(Error::io(&path))?;
        }
        Ok(there)
    }
}
