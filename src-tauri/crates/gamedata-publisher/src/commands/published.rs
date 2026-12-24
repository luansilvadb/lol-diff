//! The current release, and how contents are told apart.

use std::path::PathBuf;

use gamedata::cdn::{content_listing, FileEntry, META_FILE};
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
    pub digest: String,
    pub folder: PathBuf,
    pub db: Database,
}

/// None before the first publication.
pub(super) fn load(env: &Env) -> Result<Option<Published>> {
    let Some(index) = env.site.index()? else { return Ok(None) };
    let manifest = env.site.manifest(index.release)?;
    let folder = env.work.join("published");
    files::empty_dir(&folder)?;
    // Comparing needs no icons.
    let data: Vec<FileEntry> = manifest.files.iter().filter(|file| !file.path.starts_with("img/")).cloned().collect();
    env.site.lay_out(&data, &folder)?;
    let mut reasons = Reasons::default();
    let Some(db) = validate::read(&folder, &mut reasons) else {
        let why = reasons.finish().into_iter().map(|reason| reason.detail).collect::<Vec<_>>().join("; ");
        return Err(Error::Refused(format!("published release {} does not read: {why}", index.release)));
    };
    Ok(Some(Published { digest: content_digest(&manifest.files, &db.meta), folder, db }))
}
