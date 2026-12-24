//! Joining paths that come from downloaded data.

use std::path::{Path, PathBuf};

use crate::{Error, Result};

/// `rel` (with `/` separators) inside `base`. Parts of it come from the sources (image names,
/// the patch number), so nothing that could leave `base` is accepted.
pub fn safe_join(base: &Path, rel: &str) -> Result<PathBuf> {
    let mut path = base.to_path_buf();
    for part in rel.split('/') {
        if matches!(part, "" | "." | "..") || part.contains(['\\', ':']) {
            return Err(Error::Path(rel.to_string()));
        }
        path.push(part);
    }
    Ok(path)
}
