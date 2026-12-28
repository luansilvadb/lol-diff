//! The published tree. Its layout is the contract in `gamedata::cdn`; `robot/` beside it is what
//! the robot remembers.

mod cleanup;
mod former;
mod publish;
mod sync;

use std::path::{Path, PathBuf};

use gamedata::cdn::{file_path, format_dir, in_format, index_path, manifest_path, FileEntry, Index, Manifest};
use gamedata::SCHEMA;

pub use cleanup::cleanup;
pub use former::Former;
pub use publish::publish;
pub use sync::sync_index;

use crate::{files, Error, Result};

#[derive(Clone, Debug)]
pub struct Site {
    root: PathBuf,
    /// Whose folders these are: this code's format, except inside `Former`.
    format: u32,
}

impl Site {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), format: SCHEMA }
    }

    pub fn former(&self) -> Former {
        Former(Self { root: self.root.clone(), format: SCHEMA - 1 })
    }

    /// A contract path (with `/` separators) inside the site.
    pub fn join(&self, rel: &str) -> PathBuf {
        rel.split('/').fold(self.root.clone(), |path, part| path.join(part))
    }

    // A path of the contract, which names the folder of this code's format, in this site's.
    fn at(&self, path: &str) -> PathBuf {
        self.join(&in_format(path, self.format))
    }

    pub fn robot(&self, name: &str) -> PathBuf {
        self.at(&format!("robot/{}/{name}", format_dir()))
    }

    pub fn blob(&self, file: &FileEntry) -> PathBuf {
        self.at(&file_path(file))
    }

    pub fn index(&self) -> Result<Option<Index>> {
        files::read_json(&self.at(&index_path()))
    }

    pub fn write_index(&self, index: &Index) -> Result<()> {
        files::write_json(&self.at(&index_path()), index, true).map(|_| ())
    }

    pub fn manifest(&self, release: u32) -> Result<Manifest> {
        let path = self.at(&manifest_path(release));
        let manifest: Option<Manifest> = files::read_json(&path)?;
        let manifest = manifest.ok_or_else(|| Error::Refused(format!("release {release} is not kept")))?;
        manifest.check_as(self.format)?;
        Ok(manifest)
    }

    /// The releases that still have a manifest, oldest first.
    pub fn releases(&self) -> Result<Vec<u32>> {
        let folder = self.join(&format!("{}/manifests", format_dir()));
        if !folder.exists() {
            return Ok(Vec::new());
        }
        let mut releases = Vec::new();
        for entry in std::fs::read_dir(&folder).map_err(Error::io(&folder))? {
            let name = entry.map_err(Error::io(&folder))?.file_name();
            releases.extend(name.to_str().and_then(|name| name.strip_suffix(".json")?.parse::<u32>().ok()));
        }
        releases.sort_unstable();
        Ok(releases)
    }

    /// Stores the contents of a database folder that the site does not have yet.
    pub fn add(&self, folder: &Path, list: &[FileEntry]) -> Result<()> {
        for file in list {
            let blob = self.blob(file);
            if !blob.exists() {
                files::write(&blob, &files::read(&folder.join(&file.path))?)?;
            }
        }
        Ok(())
    }

    /// Lays stored files out as a database folder, checking each against its hash.
    pub fn lay_out(&self, list: &[FileEntry], folder: &Path) -> Result<()> {
        for file in list {
            gamedata::cdn::check_path(&file.path)?;
            let bytes = files::read(&self.blob(file))?;
            if files::sha256(&bytes) != file.sha256 {
                return Err(Error::Refused(format!("stored file of {} does not match its hash", file.path)));
            }
            files::write(&folder.join(&file.path), &bytes)?;
        }
        Ok(())
    }
}
