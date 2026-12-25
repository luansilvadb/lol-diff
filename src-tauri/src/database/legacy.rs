//! The database older versions of the app built in the data folder: `data`, and `data-tmp` while
//! building. Removed once a base of the new format is on screen, and only a folder that holds
//! nothing but what those versions wrote. Nothing else in the data folder is touched.

mod written;

use std::fs;
use std::path::{Path, PathBuf};

use written::{by_a_base, by_the_builder, Rule};

/// What `folder` holds, deepest first, when `allowed` takes every entry. None at the first one it
/// does not, or that is a link: then the whole folder stays.
fn contents(folder: &Path, inside: &[String], allowed: Rule) -> Option<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).ok()? {
        let entry = entry.ok()?;
        let name = entry.file_name().into_string().ok()?;
        let kind = entry.file_type().ok()?;
        let path = entry.path();
        // Neither a folder nor a file: a link.
        if !(kind.is_dir() || kind.is_file()) || !allowed(inside, &name, kind.is_dir()) {
            return None;
        }
        if kind.is_dir() {
            let deeper: Vec<String> = inside.iter().cloned().chain([name]).collect();
            found.extend(contents(&path, &deeper, allowed)?);
        }
        found.push(path);
    }
    Some(found)
}

/// A folder and not a link to one, which reading would follow.
fn is_real_folder(folder: &Path) -> bool {
    fs::symlink_metadata(folder).is_ok_and(|found| found.is_dir())
}

/// meta.json and champions.json are what make a folder a base of the old app.
fn is_old_base(folder: &Path) -> bool {
    let meta = fs::read(folder.join("meta.json")).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    is_real_folder(folder) && meta.is_some_and(|meta| meta["version"].is_string()) && folder.join("champions.json").is_file()
}

fn remove_folder(folder: &Path, allowed: Rule) -> Option<()> {
    let mut entries = contents(folder, &[], allowed)?;
    // The two files that identify it go last: a removal cut short is finished at a later start.
    entries.sort_by_key(|path| *path == folder.join("meta.json") || *path == folder.join("champions.json"));
    for path in entries {
        let removed = if path.is_dir() { fs::remove_dir(&path) } else { fs::remove_file(&path) };
        removed.ok()?;
    }
    fs::remove_dir(folder).ok()
}

// What cannot be removed now (a file in use) is tried again at the next look.
pub fn remove(root: &Path) {
    let base = root.join("data");
    if is_old_base(&base) {
        let _ = remove_folder(&base, by_a_base);
    }
    // meta.json was the last file of a build: one cut short has nothing to identify it but its name
    // and that everything in it is what the builder wrote.
    let building = root.join("data-tmp");
    if is_old_base(&building) {
        let _ = remove_folder(&building, by_a_base);
    } else if is_real_folder(&building) {
        let _ = remove_folder(&building, by_the_builder);
    }
}

#[cfg(test)]
mod tests;
