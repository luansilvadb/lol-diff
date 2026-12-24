//! Exchanging one folder for another.

use std::fs;
use std::path::Path;

use crate::Result;

/// Puts the folder `new` where `target` is, keeping `target` as `old` until `new` is in place and
/// bringing it back if that fails. `rename` is given so a test can make it fail.
pub fn swap(new: &Path, target: &Path, old: &Path, rename: impl Fn(&Path, &Path) -> Result<()>) -> Result<()> {
    let replacing = target.exists();
    if replacing {
        rename(target, old)?;
    }
    if let Err(error) = rename(new, target) {
        if replacing {
            rename(old, target)?;
        }
        return Err(error);
    }
    if replacing {
        // A leftover is removed by the next run.
        let _ = fs::remove_dir_all(old);
    }
    Ok(())
}
