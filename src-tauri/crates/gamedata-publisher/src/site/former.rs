//! What the format before this one left in the site. The first runs of a new format start from it,
//! and nothing ever writes there: the apps of that format still read it, so this only reads.

use std::path::{Path, PathBuf};

use gamedata::cdn::{FileEntry, Index, Manifest};

use super::Site;
use crate::Result;

#[derive(Debug)]
pub struct Former(pub(super) Site);

impl Former {
    pub fn index(&self) -> Result<Option<Index>> {
        self.0.index()
    }

    pub fn manifest(&self, release: u32) -> Result<Manifest> {
        self.0.manifest(release)
    }

    pub fn blob(&self, file: &FileEntry) -> PathBuf {
        self.0.blob(file)
    }

    pub fn robot(&self, name: &str) -> PathBuf {
        self.0.robot(name)
    }

    pub fn lay_out(&self, list: &[FileEntry], folder: &Path) -> Result<()> {
        self.0.lay_out(list, folder)
    }
}
