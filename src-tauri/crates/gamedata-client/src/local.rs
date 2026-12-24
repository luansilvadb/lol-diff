//! The content of one file of a manifest: from a copy already on this PC when there is one, else
//! from the site. Either way it is checked against its size and hash.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gamedata::cdn::{file_path, FileEntry};

use crate::disk::read_limited;
use crate::hash::is_content;
use crate::{Base, Error, Fetch, Origin, Result};

/// Where copies may be found.
#[derive(Default)]
pub struct Local {
    by_hash: HashMap<String, PathBuf>,
    folder: Option<PathBuf>,
}

impl Local {
    /// The files the manifest of `base` lists, found by content whatever their path.
    pub fn base(base: Option<&Base>) -> Self {
        let mut local = Self::default();
        if let Some(base) = base {
            local.list(base);
        }
        local
    }

    /// A folder that may have no manifest: also looked in by path.
    pub fn folder(dir: &Path) -> Self {
        let mut local = Self::base(Base::read(dir, Origin::Installed).as_ref());
        local.folder = Some(dir.to_path_buf());
        local
    }

    fn list(&mut self, base: &Base) {
        let copies = base.manifest.files.iter().map(|file| (file.sha256.clone(), base.dir.join(&file.path)));
        self.by_hash.extend(copies);
    }

    pub fn obtain(&self, fetch: &dyn Fetch, entry: &FileEntry) -> Result<Vec<u8>> {
        let same_path = self.folder.as_ref().map(|dir| dir.join(&entry.path));
        for copy in self.by_hash.get(&entry.sha256).cloned().into_iter().chain(same_path) {
            if let Some(bytes) = read_limited(&copy, entry.size).filter(|bytes| is_content(bytes, entry)) {
                return Ok(bytes);
            }
        }
        download(fetch, entry)
    }
}

pub fn download(fetch: &dyn Fetch, entry: &FileEntry) -> Result<Vec<u8>> {
    let bytes = fetch.fetch(&file_path(entry), entry.size)?;
    if is_content(&bytes, entry) {
        Ok(bytes)
    } else {
        Err(Error::Mismatch(entry.path.clone()))
    }
}
