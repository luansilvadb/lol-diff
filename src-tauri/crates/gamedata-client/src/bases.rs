//! The bases of this PC and which one to show.

use std::cmp::Reverse;
use std::fs;
use std::path::PathBuf;

use crate::layout::{release_folder, release_of};
use crate::seal::LOCAL_RELEASE;
use crate::{is_readable, Base, Origin};

/// The bases installed under `root` (`<root>/<release>/`) and the one that came with the
/// installer (`bundled`, never written). The work on them is in `install`, `update`, `repair` and
/// `cleanup`.
#[derive(Clone, Debug)]
pub struct Bases {
    pub(crate) root: PathBuf,
    pub(crate) bundled: PathBuf,
    local_first: bool,
}

impl Bases {
    pub fn new(root: impl Into<PathBuf>, bundled: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), bundled: bundled.into(), local_first: false }
    }

    /// With `yes`, a base built on this PC (`seal`) that came as the bundled one is shown whatever
    /// was downloaded: any published release is newer, and whoever builds a base wants to see it.
    pub fn local_first(self, yes: bool) -> Self {
        Self { local_first: yes, ..self }
    }

    /// Whether `base` stays on screen whatever is published.
    pub(crate) fn keeps(&self, base: &Base) -> bool {
        self.local_first && base.origin == Origin::Bundled && base.release() == LOCAL_RELEASE
    }

    /// The installed base of `release`, when its folder is complete and holds that release.
    pub(crate) fn installed(&self, release: u32) -> Option<Base> {
        let folder = self.root.join(release_folder(release));
        Base::read(&folder, Origin::Installed).filter(|base| base.release() == release)
    }

    /// The newest base: the highest release, or the local one with `local_first`. At the same
    /// release the bundled one, unless the installed one was downloaded to replace it.
    pub fn active(&self) -> Option<Base> {
        self.ranked().into_iter().next()
    }

    /// The base to show: the newest one the app can read, so a damaged download leaves the one of
    /// the installer on screen until it is mended.
    pub fn readable(&self) -> Option<Base> {
        self.ranked().into_iter().find(is_readable)
    }

    fn ranked(&self) -> Vec<Base> {
        let installed = fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| release_of(&entry.file_name().to_string_lossy()))
            .filter_map(|release| self.installed(release));
        let bundled = Base::read(&self.bundled, Origin::Bundled);
        let mut bases: Vec<Base> = bundled.into_iter().chain(installed).collect();
        bases.sort_by_key(|base| Reverse((self.keeps(base), base.release(), preference(base))));
        bases
    }
}

fn preference(base: &Base) -> u8 {
    match base.origin {
        Origin::Installed if base.replaces_bundled() => 2,
        Origin::Bundled => 1,
        Origin::Installed => 0,
    }
}
