//! The icons the site already holds, by the URL they came from, so they are not fetched again.

use std::collections::BTreeMap;

use gamedata::cdn::{file_name, FileEntry};

use crate::site::Site;
use crate::{files, Result};

const FILE: &str = "icons.json";

/// Key to the hash of the stored PNG. Only the URLs of one patch are kept: an older one is
/// never asked for again, and would make the file grow with every patch.
#[derive(Debug, Default)]
pub struct IconCache(BTreeMap<String, String>);

/// The stored file of an icon with this hash.
pub fn stored_icon(sha256: &str) -> FileEntry {
    FileEntry { path: "icon.png".into(), sha256: sha256.into(), size: 0 }
}

impl IconCache {
    pub fn load(site: &Site, warnings: &mut Vec<String>) -> Result<Self> {
        Ok(Self(files::read_memory(&site.robot(FILE), warnings)?.unwrap_or_default()))
    }

    pub fn save(&self, site: &Site) -> Result<()> {
        files::write_json(&site.robot(FILE), &self.0, false).map(|_| ())
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    pub fn insert(&mut self, key: String, sha256: String) {
        self.0.insert(key, sha256);
    }

    /// Forgets the URLs of other patches (see `candidate::cache_key`).
    pub fn keep_version(&mut self, version: &str) {
        let (path, suffix) = (format!("/cdn/{version}/"), format!("#{version}"));
        self.0.retain(|key, _| key.contains(&path) || key.ends_with(&suffix));
    }

    /// Forgets the icons whose stored file is gone.
    pub fn retain(&mut self, stored: impl Fn(&str) -> bool) {
        self.0.retain(|_, sha256| stored(&file_name(&stored_icon(sha256))));
    }
}
