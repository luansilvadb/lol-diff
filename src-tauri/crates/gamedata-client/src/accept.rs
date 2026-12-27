//! Whether a manifest may be used. Asked before anything it names is read, written or requested.

use std::collections::HashSet;

use gamedata::cdn::{ContractError, Manifest};
use gamedata::COUNTED_FILES;

use crate::layout::{MANIFEST_FILE, MARKER_FILE, TEMP_SUFFIX};
use crate::limits::{DATABASE_BYTES, FILE_BYTES};
use crate::windows_names::is_device;
use crate::{Error, Result};

pub fn accept(manifest: &Manifest) -> Result<()> {
    // Format, plain relative paths, hashes and paths listed twice.
    manifest.check()?;
    if manifest.files.is_empty() {
        return Err(Error::Refused("the manifest lists no files".into()));
    }
    if let Some(lacking) = COUNTED_FILES.iter().find(|name| !manifest.files.iter().any(|file| file.path == **name)) {
        return Err(Error::Refused(format!("the database is incomplete: the manifest lists no {lacking}")));
    }
    let names: HashSet<String> = manifest.files.iter().map(|file| file.path.to_lowercase()).collect();
    let mut total = 0u64;
    for file in &manifest.files {
        if !is_storable(&file.path.to_lowercase(), &names) {
            return Err(ContractError::Path(file.path.clone()).into());
        }
        if file.size > FILE_BYTES {
            return Err(Error::TooLarge { what: file.path.clone(), limit: FILE_BYTES });
        }
        total = total.saturating_add(file.size);
    }
    if total > DATABASE_BYTES {
        return Err(Error::TooLarge { what: "the database".into(), limit: DATABASE_BYTES });
    }
    Ok(())
}

/// `name` is in lower case, as Windows compares names.
fn is_storable(name: &str, names: &HashSet<String>) -> bool {
    let ours = matches!(name.split('/').next(), Some(MANIFEST_FILE | MARKER_FILE));
    let unusable = name.split('/').any(|part| part.ends_with(TEMP_SUFFIX) || is_device(part));
    // A name cannot be a file and also the folder of other files.
    let inside_a_file = name.match_indices('/').any(|(at, _)| names.contains(&name[..at]));
    !ours && !unusable && !inside_a_file
}
