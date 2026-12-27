//! The manifest of a database folder built on this PC (`npm run fetch-data -- --local`). It has
//! the shape of the robot's and release 0, so that any published release is newer
//! (`Bases::local_first` shows it all the same).

use std::fs;
use std::path::Path;

use gamedata::cdn::{FileEntry, Manifest, META_FILE};
use gamedata::{DbMeta, SCHEMA};

use crate::accept::accept;
use crate::disk::replace;
use crate::hash::sha256;
use crate::layout::MANIFEST_FILE;
use crate::{Error, Result};

pub(crate) const LOCAL_RELEASE: u32 = 0;

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(Error::file(path))
}

/// Every file below `folder`, with the path it has in the database (`/` separators).
fn list(folder: &Path, prefix: &str, files: &mut Vec<FileEntry>) -> Result<()> {
    for entry in fs::read_dir(folder).map_err(Error::file(folder))? {
        let entry = entry.map_err(Error::file(folder))?;
        let name = entry.file_name().into_string().map_err(|name| Error::Refused(format!("{name:?}: not a text name")))?;
        let path = format!("{prefix}{name}");
        if entry.path().is_dir() {
            list(&entry.path(), &format!("{path}/"), files)?;
        } else if path != MANIFEST_FILE {
            let bytes = read(&entry.path())?;
            files.push(FileEntry { path, sha256: sha256(&bytes), size: bytes.len() as u64 });
        }
    }
    Ok(())
}

/// Writes `manifest.json` into `dir` for the files it holds; the patch is that of `meta.json`.
pub fn seal(dir: &Path) -> Result<Manifest> {
    let not_json = |source| Error::Json { what: META_FILE.into(), source };
    let meta: DbMeta = serde_json::from_slice(&read(&dir.join(META_FILE))?).map_err(not_json)?;
    let mut files = Vec::new();
    list(dir, "", &mut files)?;
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let manifest = Manifest { format: SCHEMA, release: LOCAL_RELEASE, patch: meta.version, published_at: meta.built_at, files };
    accept(&manifest)?;
    let text = serde_json::to_string(&manifest).map_err(|source| Error::Json { what: MANIFEST_FILE.into(), source })?;
    replace(&dir.join(MANIFEST_FILE), format!("{text}\n").as_bytes())?;
    Ok(manifest)
}
