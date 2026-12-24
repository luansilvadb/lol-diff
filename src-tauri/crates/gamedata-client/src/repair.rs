//! Downloading damaged files again.

use std::collections::HashSet;
use std::path::Path;

use gamedata::cdn::FileEntry;

use crate::assemble::MARKER_TEXT;
use crate::disk::replace;
use crate::layout::MARKER_FILE;
use crate::local::{download, Local};
use crate::parallel::for_each;
use crate::{damaged, Base, Bases, Depth, Fetch, Origin, Result};

fn mend(fetch: &dyn Fetch, dir: &Path, files: &[&FileEntry]) -> Result<()> {
    for_each(files, |entry| replace(&dir.join(&entry.path), &download(fetch, entry)?))
}

impl Bases {
    /// Fetches the damaged files of `base` again and returns the base to show from then on: the
    /// same one, or a copy under the root when the damaged one is the bundled.
    pub fn repair(&self, fetch: &dyn Fetch, base: &Base, broken: &[FileEntry]) -> Result<Base> {
        // Only what the base's own manifest lists: a path from anywhere else is never written.
        let paths: HashSet<&str> = broken.iter().map(|entry| entry.path.as_str()).collect();
        let files: Vec<&FileEntry> = base.manifest.files.iter().filter(|file| paths.contains(file.path.as_str())).collect();
        if files.is_empty() {
            return Ok(base.clone());
        }
        match base.origin {
            Origin::Installed => mend(fetch, &base.dir, &files).map(|()| base.clone()),
            Origin::Bundled => self.replace_bundled(fetch, base),
        }
    }

    /// The bundled folder is read only: its release goes under the root, marked to win over it.
    fn replace_bundled(&self, fetch: &dyn Fetch, base: &Base) -> Result<Base> {
        let Some(copy) = self.installed(base.release()) else {
            return self.build(fetch, &base.manifest, &Local::base(Some(base)), true);
        };
        // Already under the root (downloaded before the installer brought the same release).
        let broken = damaged(&copy, Depth::Full);
        mend(fetch, &copy.dir, &broken.iter().collect::<Vec<_>>())?;
        replace(&copy.dir.join(MARKER_FILE), MARKER_TEXT)?;
        Ok(copy)
    }
}
