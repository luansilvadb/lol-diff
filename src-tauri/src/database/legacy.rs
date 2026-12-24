//! The database older versions of the app built in the data folder: `data`, and `data-tmp` while
//! building. Removed once a base of the new format is on screen, and only a folder that holds
//! nothing but what those versions wrote. Nothing else in the data folder is touched.

use std::fs;
use std::path::{Path, PathBuf};

const FOLDERS: [&str; 2] = ["data", "data-tmp"];
const FILES: [&str; 5] = ["meta", "champions", "items", "runes", "summoners"];
/// A file and what a write that did not finish left in its place.
const WRITTEN: [&str; 2] = ["json", "tmp-write"];

/// What `folder` holds, deepest first, when every entry is what the old builder wrote. None at the
/// first one that is not, or that is a link: then the whole folder stays.
fn contents(folder: &Path, inside: &[String]) -> Option<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().into_string().ok()?;
        let kind = entry.file_type().ok()?;
        let path = entry.path();
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name.as_str(), ""));
        let top = inside.first().map(String::as_str);
        if kind.is_dir() && (top.is_some() && top != Some("texts") || inside.is_empty() && ["texts", "img"].contains(&name.as_str())) {
            let deeper: Vec<String> = inside.iter().cloned().chain([name.clone()]).collect();
            found.extend(contents(&path, &deeper)?);
        } else {
            let expected = match top {
                None => FILES.contains(&stem) && WRITTEN.contains(&extension),
                Some("texts") => WRITTEN.contains(&extension),
                _ => extension == "png",
            };
            if !kind.is_file() || !expected {
                return None;
            }
        }
        found.push(path);
    }
    Some(found)
}

/// meta.json and champions.json are what make a folder a base of the old app.
fn is_old_base(folder: &Path) -> bool {
    let real = fs::symlink_metadata(folder).is_ok_and(|found| found.is_dir());
    let meta = fs::read(folder.join("meta.json")).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    real && meta.is_some_and(|meta| meta["version"].is_string()) && folder.join("champions.json").is_file()
}

fn remove_folder(folder: &Path) -> Option<()> {
    let mut entries = contents(folder, &[])?;
    // The two files that identify it go last: a removal cut short is finished at a later start.
    entries.sort_by_key(|path| *path == folder.join("meta.json") || *path == folder.join("champions.json"));
    for path in entries {
        let removed = if path.is_dir() { fs::remove_dir(&path) } else { fs::remove_file(&path) };
        removed.ok()?;
    }
    fs::remove_dir(folder).ok()
}

pub fn remove(root: &Path) {
    for folder in FOLDERS.map(|name| root.join(name)).iter().filter(|folder| is_old_base(folder)) {
        // What cannot be removed now (a file in use) is tried again at the next look.
        let _ = remove_folder(folder);
    }
}

#[cfg(test)]
mod tests;
