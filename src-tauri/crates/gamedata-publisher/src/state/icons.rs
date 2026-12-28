//! The icons the site already holds, by the URL they came from, so they are not fetched again.

use std::collections::BTreeMap;

use gamedata::cdn::{file_name, FileEntry};

use crate::site::Site;
use crate::{files, Result};

const FILE: &str = "icons.json";

/// Key to the hash of the stored PNG. Only the keys of the newest state of the sources are kept:
/// an older one is never asked for again, and would make the file grow with every patch.
#[derive(Debug, Default)]
pub struct IconCache(BTreeMap<String, String>);

/// The stored file of an icon with this hash.
pub fn stored_icon(sha256: &str) -> FileEntry {
    FileEntry { path: "icon.png".into(), sha256: sha256.into(), size: 0 }
}

impl IconCache {
    /// A new format starts with the icons of the one before: they are the same pictures.
    pub fn load(site: &Site, warnings: &mut Vec<String>) -> Result<Self> {
        let own = site.robot(FILE);
        let path = if own.is_file() { own } else { site.former().robot(FILE) };
        Ok(Self(files::read_memory(&path, warnings)?.unwrap_or_default()))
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

    /// Forgets the keys of other stamps (see `candidate::cache_key`).
    pub fn keep_stamp(&mut self, stamp: &str) {
        let suffix = format!("#{stamp}");
        self.0.retain(|key, _| key.ends_with(&suffix));
    }

    /// Forgets the icons whose stored file is gone.
    pub fn retain(&mut self, stored: impl Fn(&str) -> bool) {
        self.0.retain(|_, sha256| stored(&file_name(&stored_icon(sha256))));
    }
}
