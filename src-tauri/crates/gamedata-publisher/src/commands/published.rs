//! The current release, and how contents are told apart.

use std::path::{Path, PathBuf};

use gamedata::cdn::{content_listing, FileEntry, Manifest, META_FILE};
use gamedata::DbMeta;

use crate::site::Site;
use crate::validate::{self, Database, Reasons};
use crate::{files, Env, Error, Result};

/// Equal for builds that differ only in the time they were built.
pub fn content_digest(list: &[FileEntry], meta: &DbMeta) -> String {
    files::sha256(content_listing(list, meta).as_bytes())
}

/// The content digest of a release, from the stored files.
pub(super) fn release_digest(site: &Site, list: &[FileEntry]) -> Result<String> {
    let lacks = || Error::Refused("a release without meta.json".into());
    let meta = list.iter().find(|file| file.path == META_FILE).ok_or_else(lacks)?;
    let meta: DbMeta = files::read_json(&site.blob(meta))?.ok_or_else(lacks)?;
    Ok(content_digest(list, &meta))
}

pub(super) struct Published {
    /// None for the newest release of the format before, which stands in until this one has its
    /// own: what is new is compared with it and never taken for it.
    pub release: Option<u32>,
    pub digest: String,
    pub folder: PathBuf,
    pub db: Database,
}

fn read(env: &Env, manifest: &Manifest, lay_out: impl Fn(&[FileEntry], &Path) -> Result<()>) -> Result<Published> {
    let folder = env.work.join("published");
    files::empty_dir(&folder)?;
    // Comparing needs no icons.
    let data: Vec<FileEntry> = manifest.files.iter().filter(|file| !file.path.starts_with("img/")).cloned().collect();
    lay_out(&data, &folder)?;
    let mut reasons = Reasons::default();
    let Some(db) = validate::read(&folder, &mut reasons) else {
        let why = reasons.finish().into_iter().map(|reason| reason.detail).collect::<Vec<_>>().join("; ");
        return Err(Error::Refused(format!("published release {} does not read: {why}", manifest.release)));
    };
    let digest = content_digest(&manifest.files, &db.meta);
    Ok(Published { release: Some(manifest.release), digest, folder, db })
}

fn former(env: &Env) -> Result<Option<Published>> {
    let former = env.site.former();
    let Some(index) = former.index()? else { return Ok(None) };
    let manifest = former.manifest(index.release)?;
    let published = read(env, &manifest, |list, folder| former.lay_out(list, folder))?;
    Ok(Some(Published { release: None, ..published }))
}

/// None when there is nothing to compare with: before the first publication of all.
pub(super) fn load(env: &Env, warnings: &mut Vec<String>) -> Result<Option<Published>> {
    if let Some(index) = env.site.index()? {
        let manifest = env.site.manifest(index.release)?;
        return read(env, &manifest, |list, folder| env.site.lay_out(list, folder)).map(Some);
    }
    // A new format may not read what the one before wrote: it goes on without, and says so.
    Ok(former(env).unwrap_or_else(|error| {
        warnings.push(format!("the database of the format before does not read, so nothing is compared with it: {error}"));
        None
    }))
}
