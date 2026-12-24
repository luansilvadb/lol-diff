//! Removes what no kept release uses. Only names the robot itself writes are ever touched.

use std::collections::HashSet;
use std::path::Path;

use gamedata::cdn::{file_name, format_dir, manifest_path, FileEntry};

use super::Site;
use crate::limits::KEPT_RELEASES;
use crate::state::IconCache;
use crate::{Error, Result};

fn is_stored_name(name: &str) -> bool {
    let hash = name.split('.').next().unwrap_or_default();
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

fn remove(path: &Path) -> Result<()> {
    std::fs::remove_file(path).map_err(Error::io(path))
}

/// Keeps the newest manifests, and the files they or `spared` name: those of the build that is
/// held or being judged.
pub fn cleanup(site: &Site, spared: &[FileEntry], icons: &mut IconCache) -> Result<()> {
    let releases = site.releases()?;
    let (old, kept) = releases.split_at(releases.len().saturating_sub(KEPT_RELEASES));
    let mut used: HashSet<String> = HashSet::new();
    for &release in kept {
        used.extend(site.manifest(release)?.files.iter().map(file_name));
    }
    used.extend(spared.iter().map(file_name));
    for &release in old {
        remove(&site.join(&manifest_path(release)))?;
    }
    let folder = site.join(&format!("{}/files", format_dir()));
    if folder.exists() {
        for entry in std::fs::read_dir(&folder).map_err(Error::io(&folder))? {
            let entry = entry.map_err(Error::io(&folder))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if is_stored_name(&name) && !used.contains(&name) {
                remove(&entry.path())?;
            }
        }
    }
    icons.retain(|name| used.contains(name));
    Ok(())
}
