//! Writes one complete database folder.

use std::fs;
use std::path::Path;

use gamedata::cdn::Manifest;

use crate::disk::{replace, write_durably};
use crate::layout::{MANIFEST_FILE, MARKER_FILE};
use crate::local::Local;
use crate::parallel::for_each;
use crate::{Error, Fetch, Result};

pub const MARKER_TEXT: &[u8] = b"Stands in for the database of the installer, which was damaged.\n";

/// Writes the files of `manifest` into `dir`, emptied first. `manifest.json` comes last: a folder
/// that has it is complete. `marked`: it is to win over the bundled base of the same release.
pub fn assemble(dir: &Path, manifest: &Manifest, local: &Local, fetch: &dyn Fetch, marked: bool) -> Result<()> {
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(Error::file(dir))?;
    }
    for_each(&manifest.files, |entry| write_durably(&dir.join(&entry.path), &local.obtain(fetch, entry)?))?;
    // An antivirus may take a file away right after it was written.
    for entry in &manifest.files {
        if !fs::metadata(dir.join(&entry.path)).is_ok_and(|found| found.len() == entry.size) {
            return Err(Error::Mismatch(entry.path.clone()));
        }
    }
    if marked {
        write_durably(&dir.join(MARKER_FILE), MARKER_TEXT)?;
    }
    let text = serde_json::to_vec(manifest).map_err(|source| Error::Json { what: MANIFEST_FILE.into(), source })?;
    replace(&dir.join(MANIFEST_FILE), &text)
}
