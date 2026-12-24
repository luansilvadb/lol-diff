//! Installing a release next to the others. No folder in use is ever changed: the release is
//! assembled aside and renamed to a name that does not exist.

use std::fs;
use std::path::Path;

use gamedata::cdn::Manifest;

use crate::assemble::assemble;
use crate::disk::rename;
use crate::layout::{aside_folder, release_folder, staging_folder};
use crate::local::Local;
use crate::remote::read_manifest;
use crate::{Base, Bases, Error, Fetch, Result};

impl Bases {
    /// Installs `release` of the site, copying from `active` what it already has.
    pub fn install(&self, fetch: &dyn Fetch, release: u32, active: Option<&Base>) -> Result<Base> {
        if let Some(there) = self.installed(release) {
            return Ok(there);
        }
        let manifest = read_manifest(fetch, release)?;
        self.build(fetch, &manifest, &Local::base(active), false)
    }

    pub(crate) fn build(&self, fetch: &dyn Fetch, manifest: &Manifest, local: &Local, marked: bool) -> Result<Base> {
        let staging = self.root.join(staging_folder(manifest.release));
        let built = assemble(&staging, manifest, local, fetch, marked).and_then(|()| self.commit(&staging, manifest.release));
        if built.is_err() {
            let _ = fs::remove_dir_all(&staging);
        }
        built
    }

    fn commit(&self, staging: &Path, release: u32) -> Result<Base> {
        let target = self.root.join(release_folder(release));
        // Only an unusable leftover is moved: a base that reads is never replaced.
        if target.exists() && self.installed(release).is_none() {
            rename(&target, &self.root.join(aside_folder(release)))?;
        }
        if !target.exists() {
            rename(staging, &target)?;
        } else {
            // Another copy of the app installed it meanwhile.
            let _ = fs::remove_dir_all(staging);
        }
        let unreadable = || Error::Refused(format!("release {release} cannot be read after installing it"));
        self.installed(release).ok_or_else(unreadable)
    }
}
