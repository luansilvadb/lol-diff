//! The current release as one plain folder, for the installer.

use std::fs;
use std::path::{Path, PathBuf};

use gamedata::cdn::{Manifest, META_FILE};

use crate::assemble::assemble;
use crate::disk::rename;
use crate::layout::MANIFEST_FILE;
use crate::local::Local;
use crate::remote::{read_index, read_manifest};
use crate::swap::swap;
use crate::{Error, Fetch, Result};

/// Downloads the current release into `out`, with its `manifest.json`. It is assembled next to
/// `out`, reusing the files already there, and takes its place only when complete.
pub fn prepare(fetch: &dyn Fetch, out: &Path) -> Result<Manifest> {
    let out = std::path::absolute(out).map_err(Error::file(out))?;
    let (new, old) = (sibling(&out, ".gamedata-partial")?, sibling(&out, ".gamedata-old")?);
    recover(&out, &old)?;
    refuse_other_folders(&out)?;
    let manifest = read_manifest(fetch, read_index(fetch)?.release)?;
    let done = assemble(&new, &manifest, &Local::folder(&out), fetch, false).and_then(|()| swap(&new, &out, &old, rename));
    if done.is_err() {
        let _ = fs::remove_dir_all(&new);
    }
    done.map(|()| manifest)
}

fn sibling(out: &Path, suffix: &str) -> Result<PathBuf> {
    let name = out.file_name().ok_or_else(|| Error::Refused(format!("{}: not a folder name", out.display())))?;
    let mut name = name.to_os_string();
    name.push(suffix);
    Ok(out.with_file_name(name))
}

/// A run killed between the two renames left the previous folder under its other name.
fn recover(out: &Path, old: &Path) -> Result<()> {
    match (old.exists(), out.exists()) {
        (false, _) => Ok(()),
        (true, false) => rename(old, out),
        (true, true) => fs::remove_dir_all(old).map_err(Error::file(old)),
    }
}

/// The swap deletes what was in `out`: only an empty folder or a database is replaced.
fn refuse_other_folders(out: &Path) -> Result<()> {
    if !out.exists() || out.join(MANIFEST_FILE).is_file() || out.join(META_FILE).is_file() {
        return Ok(());
    }
    if fs::read_dir(out).map_err(Error::file(out))?.next().is_none() {
        return Ok(());
    }
    Err(Error::Refused(format!("{}: has files and is not a database folder", out.display())))
}
