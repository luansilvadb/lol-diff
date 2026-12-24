//! Reading and writing files so that an interruption never leaves a half one in use.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::layout::TEMP_SUFFIX;
use crate::{Error, Result};

/// Reaches the disk before returning: a folder is only renamed into place once its files would
/// survive a power cut.
pub fn write_durably(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(Error::file(parent))?;
    }
    let written = File::create(path).and_then(|mut file| {
        file.write_all(bytes)?;
        file.sync_all()
    });
    written.map_err(Error::file(path))
}

/// Replaces one file in one step: a reader sees the old content or the new one.
pub fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut temp = OsString::from(path);
    temp.push(TEMP_SUFFIX);
    let temp = PathBuf::from(temp);
    let replaced = write_durably(&temp, bytes).and_then(|()| rename(&temp, path));
    if replaced.is_err() {
        let _ = fs::remove_file(&temp);
    }
    replaced
}

/// `rename` that tries again for about 3 s: on Windows an antivirus that has just opened a new
/// file makes renaming it, or its folder, fail for a moment.
pub fn rename(from: &Path, to: &Path) -> Result<()> {
    let mut wait = Duration::from_millis(50);
    loop {
        match fs::rename(from, to) {
            Err(error) if error.kind() != io::ErrorKind::NotFound && wait < Duration::from_secs(2) => {
                thread::sleep(wait);
                wait *= 2;
            }
            result => return result.map_err(Error::file(to)),
        }
    }
}

/// None when the file is missing, unreadable or larger than `limit`.
pub fn read_limited(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path).ok()?.take(limit.saturating_add(1)).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}
