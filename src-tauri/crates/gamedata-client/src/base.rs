//! A complete database folder on this PC.

use std::path::{Path, PathBuf};

use gamedata::cdn::Manifest;

use crate::accept::accept;
use crate::disk::read_limited;
use crate::layout::{MANIFEST_FILE, MARKER_FILE};
use crate::limits::MANIFEST_BYTES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Came with the installer: read only.
    Bundled,
    /// Under the root, written by this crate.
    Installed,
}

#[derive(Clone, Debug)]
pub struct Base {
    pub dir: PathBuf,
    pub origin: Origin,
    pub manifest: Manifest,
}

impl Base {
    /// None unless the folder has a manifest of this format whose paths can be trusted.
    pub(crate) fn read(dir: &Path, origin: Origin) -> Option<Self> {
        let bytes = read_limited(&dir.join(MANIFEST_FILE), MANIFEST_BYTES)?;
        let manifest = serde_json::from_slice(&bytes).ok()?;
        accept(&manifest).ok()?;
        Some(Self { dir: dir.to_path_buf(), origin, manifest })
    }

    pub fn release(&self) -> u32 {
        self.manifest.release
    }

    pub fn patch(&self) -> &str {
        &self.manifest.patch
    }

    /// Downloaded to stand in for a damaged bundled base.
    pub fn replaces_bundled(&self) -> bool {
        self.origin == Origin::Installed && self.dir.join(MARKER_FILE).is_file()
    }
}
