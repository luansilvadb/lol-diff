//! The published tree. Its layout is the contract in `gamedata::cdn`; `robot/` beside it is what the
//! robot remembers. The folders of other formats are never touched: older apps still read them.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use gamedata::cdn::{check_path, file_name, file_path, format_dir, index_path, manifest_path, FileEntry, Index, Manifest};
use gamedata::SCHEMA;
use gamedata_builder::output::write_file;
use serde::de::DeserializeOwned;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{Error, Result, State};

/// Releases that stay, for going back and for an app in the middle of a download.
const KEPT: usize = 5;

pub struct Site(PathBuf);

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// None when the file does not exist.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = std::fs::read(path).map_err(Error::io(path))?;
    serde_json::from_slice(&bytes).map(Some).map_err(Error::json(path))
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let text = serde_json::to_string(value).map_err(Error::json(path))? + "\n";
    Ok(write_file(path, text.as_bytes())?)
}

fn names(folder: &Path) -> Result<Vec<String>> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    let entries = std::fs::read_dir(folder).map_err(Error::io(folder))?;
    entries.map(|entry| Ok(entry.map_err(Error::io(folder))?.file_name().to_string_lossy().into_owned())).collect()
}

fn walk(folder: &Path, prefix: &str, out: &mut Vec<FileEntry>) -> Result<()> {
    for name in names(folder)? {
        let (path, rel) = (folder.join(&name), format!("{prefix}{name}"));
        if path.is_dir() {
            walk(&path, &format!("{rel}/"), out)?;
        } else {
            check_path(&rel)?;
            let bytes = std::fs::read(&path).map_err(Error::io(&path))?;
            out.push(FileEntry { path: rel, sha256: sha256(&bytes), size: bytes.len() as u64 });
        }
    }
    Ok(())
}

/// Every file of a database folder, sorted by path.
pub fn files_of(folder: &Path) -> Result<Vec<FileEntry>> {
    let mut files = Vec::new();
    walk(folder, "", &mut files)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

impl Site {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Site(root.into())
    }

    // A path of the contract, with `/` separators.
    fn at(&self, path: &str) -> PathBuf {
        path.split('/').fold(self.0.clone(), |folder, part| folder.join(part))
    }

    fn state_path(&self) -> PathBuf {
        self.at(&format!("robot/{}/state.json", format_dir()))
    }

    pub fn state(&self) -> Result<State> {
        Ok(read_json(&self.state_path())?.unwrap_or_default())
    }

    pub fn remember(&self, state: &State) -> Result<()> {
        write_json(&self.state_path(), state)
    }

    fn manifest(&self, release: u32) -> Result<Option<Manifest>> {
        read_json(&self.at(&manifest_path(release)))
    }

    /// The newest release; None before the first publication.
    pub fn current(&self) -> Result<Option<Manifest>> {
        let index: Option<Index> = read_json(&self.at(&index_path()))?;
        index.map_or(Ok(None), |index| self.manifest(index.release))
    }

    // Oldest first.
    fn releases(&self) -> Result<Vec<u32>> {
        let names = names(&self.at(&format!("{}/manifests", format_dir())))?;
        let mut all: Vec<u32> = names.iter().filter_map(|name| name.strip_suffix(".json")?.parse().ok()).collect();
        all.sort_unstable();
        Ok(all)
    }

    /// The newest release whose files are not those of the current one.
    pub fn before(&self) -> Result<Option<Manifest>> {
        let Some(current) = self.current()? else { return Ok(None) };
        for release in self.releases()?.into_iter().rev().filter(|release| *release < current.release) {
            if let Some(manifest) = self.manifest(release)?.filter(|manifest| manifest.files != current.files) {
                return Ok(Some(manifest));
            }
        }
        Ok(None)
    }

    /// The text of one file of a release; None when it lacks it.
    pub fn text(&self, release: &Manifest, file: &str) -> Option<String> {
        let entry = release.files.iter().find(|entry| entry.path == file)?;
        std::fs::read_to_string(self.at(&file_path(entry))).ok()
    }

    /// One new release: the files, then the manifest, then the index last, so that no app reads of a
    /// release before all of it is there. `folder` is where the files are that the site may lack.
    pub fn publish(&self, patch: &str, files: Vec<FileEntry>, folder: &Path, now: String) -> Result<u32> {
        let release = self.releases()?.last().map_or(1, |last| last + 1);
        for entry in &files {
            let stored = self.at(&file_path(entry));
            if !stored.exists() {
                let from = folder.join(&entry.path);
                write_file(&stored, &std::fs::read(&from).map_err(Error::io(&from))?)?;
            }
        }
        let manifest = Manifest { format: SCHEMA, release, patch: patch.into(), published_at: now.clone(), files };
        manifest.check()?;
        write_json(&self.at(&manifest_path(release)), &manifest)?;
        write_json(&self.at(&index_path()), &Index { format: SCHEMA, release, patch: patch.into(), published_at: now })?;
        self.forget_old()?;
        Ok(release)
    }

    // What no kept release uses goes.
    fn forget_old(&self) -> Result<()> {
        let releases = self.releases()?;
        let (old, kept) = releases.split_at(releases.len().saturating_sub(KEPT));
        let mut used = HashSet::new();
        for release in kept {
            used.extend(self.manifest(*release)?.into_iter().flat_map(|manifest| manifest.files).map(|entry| file_name(&entry)));
        }
        let stored = self.at(&format!("{}/files", format_dir()));
        let unused = names(&stored)?.into_iter().filter(|name| !used.contains(name)).map(|name| stored.join(name));
        for path in old.iter().map(|release| self.at(&manifest_path(*release))).chain(unused) {
            std::fs::remove_file(&path).map_err(Error::io(&path))?;
        }
        Ok(())
    }
}
