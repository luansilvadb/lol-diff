//! Removes the releases nobody uses and what interrupted installations left.

use std::fs;
use std::io::ErrorKind;

use crate::layout::{is_leftover, release_folder, release_of, MANIFEST_FILE};
use crate::{Bases, Error, Origin, Result};

impl Bases {
    /// Only folders under the root with names this crate creates are touched, and never the active
    /// base. For a moment when nothing shows an older one: the start of the app. It goes on past a
    /// folder that cannot be removed and reports the first such failure.
    pub fn clean(&self) -> Result<()> {
        let active = self.active();
        // The installed app shares the root, and a local base makes none of its releases old.
        if active.as_ref().is_some_and(|base| self.keeps(base)) {
            return Ok(());
        }
        let active = active.filter(|base| base.origin == Origin::Installed);
        let keep = active.map(|base| release_folder(base.release()));
        let entries = match fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(Error::file(&self.root)(error)),
        };
        let mut outcome = Ok(());
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let ours = release_of(&name).is_some() || is_leftover(&name);
            // A link or junction is not a folder here: nothing outside the root is ever followed.
            if !ours || keep.as_ref() == Some(&name) || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let folder = entry.path();
            // The manifest goes first: a removal cut short never leaves a folder that looks complete.
            let _ = fs::remove_file(folder.join(MANIFEST_FILE));
            if let Err(error) = fs::remove_dir_all(&folder) {
                outcome = outcome.and(Err(Error::file(&folder)(error)));
            }
        }
        outcome
    }
}
