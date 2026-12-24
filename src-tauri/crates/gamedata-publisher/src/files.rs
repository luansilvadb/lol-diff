//! Reading, hashing and writing the files.

use std::path::Path;

use gamedata::cdn::{check_path, FileEntry};
use gamedata_builder::output::write_file;
use serde::de::DeserializeOwned;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{Error, Result};

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(Error::io(path))
}

/// Atomic: an interrupted run leaves no half file behind.
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    Ok(write_file(path, bytes)?)
}

/// None when the file does not exist; an unreadable one is an error, never a silent default.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    if !path.is_file() {
        return Ok(None);
    }
    serde_json::from_slice(&read(path)?).map(Some).map_err(Error::json(path))
}

/// Writes only what differs, so an idle run changes nothing. Says whether it wrote.
pub fn write_json<T: Serialize>(path: &Path, value: &T, pretty: bool) -> Result<bool> {
    let text = if pretty { serde_json::to_string_pretty(value) } else { serde_json::to_string(value) };
    let text = text.map_err(Error::json(path))? + "\n";
    if std::fs::read(path).is_ok_and(|old| old == text.as_bytes()) {
        return Ok(false);
    }
    write(path, text.as_bytes())?;
    Ok(true)
}

/// A scratch folder without what an earlier run left.
pub fn empty_dir(path: &Path) -> Result<()> {
    if path.exists() {
        std::fs::remove_dir_all(path).map_err(Error::io(path))?;
    }
    std::fs::create_dir_all(path).map_err(Error::io(path))
}

fn walk(folder: &Path, prefix: &str, out: &mut Vec<FileEntry>) -> Result<()> {
    for entry in std::fs::read_dir(folder).map_err(Error::io(folder))? {
        let entry = entry.map_err(Error::io(folder))?;
        let rel = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            walk(&entry.path(), &format!("{rel}/"), out)?;
        } else {
            check_path(&rel)?;
            let bytes = read(&entry.path())?;
            out.push(FileEntry { path: rel, sha256: sha256(&bytes), size: bytes.len() as u64 });
        }
    }
    Ok(())
}

/// Every file of a database folder, sorted by path.
pub fn list(folder: &Path) -> Result<Vec<FileEntry>> {
    let mut files = Vec::new();
    walk(folder, "", &mut files)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}
