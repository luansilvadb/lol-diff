//! Writing the files of the database.

mod color_key;
mod download;

use std::path::Path;

pub use download::download_icons;

use crate::{Error, Result};

/// Through a temporary file, so an interrupted run leaves no half file behind.
pub fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let failed = |source| Error::Io { path: path.to_path_buf(), source };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    // Named after the thread: two downloads may be writing the same file.
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{:?}.part", std::thread::current().id()));
    std::fs::write(&temporary, bytes).map_err(failed)?;
    std::fs::rename(&temporary, path).map_err(failed)
}
