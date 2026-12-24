//! Whether the files of a base are still what its manifest says.

use std::fs;
use std::path::Path;

use gamedata::cdn::FileEntry;

use crate::disk::read_limited;
use crate::hash::is_content;
use crate::Base;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// Every file is there with its size; the JSON files, which the app parses, are also hashed.
    Quick,
    /// Every file is hashed.
    Full,
}

fn is_intact(dir: &Path, entry: &FileEntry, depth: Depth) -> bool {
    let path = dir.join(&entry.path);
    if !fs::metadata(&path).is_ok_and(|found| found.is_file() && found.len() == entry.size) {
        return false;
    }
    let hashed = depth == Depth::Full || entry.path.to_ascii_lowercase().ends_with(".json");
    !hashed || read_limited(&path, entry.size).is_some_and(|bytes| is_content(&bytes, entry))
}

/// Whether the app can read `base`: its JSON files are whole. A missing picture does not count.
pub fn is_readable(base: &Base) -> bool {
    let mut data = base.manifest.files.iter().filter(|entry| entry.path.to_ascii_lowercase().ends_with(".json"));
    data.all(|entry| is_intact(&base.dir, entry, Depth::Quick))
}

/// The files of `base` that are missing or changed.
pub fn damaged(base: &Base, depth: Depth) -> Vec<FileEntry> {
    base.manifest.files.iter().filter(|entry| !is_intact(&base.dir, entry, depth)).cloned().collect()
}
