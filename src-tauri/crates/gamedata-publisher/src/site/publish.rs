//! One new release: the files, then the manifest, then the index last, so an app never reads of a
//! release before all of it is there.

use std::path::Path;

use gamedata::cdn::{manifest_path, FileEntry, Index, Manifest};
use gamedata::SCHEMA;

use super::Site;
use crate::{files, Result};

/// `from` holds the files when the site may not have them yet (a rollback's are already there).
pub fn publish(site: &Site, patch: &str, list: &[FileEntry], from: Option<&Path>, now: String) -> Result<u32> {
    let release = site.index()?.map_or(1, |index| index.release + 1);
    if let Some(folder) = from {
        site.add(folder, list)?;
    }
    let manifest = Manifest {
        format: SCHEMA,
        release,
        patch: patch.to_string(),
        published_at: now.clone(),
        files: list.to_vec(),
    };
    manifest.check()?;
    files::write_json(&site.join(&manifest_path(release)), &manifest, false)?;
    site.write_index(&Index {
        format: SCHEMA,
        release,
        patch: manifest.patch,
        published_at: now.clone(),
        checked_at: now,
        held: None,
    })?;
    Ok(release)
}
