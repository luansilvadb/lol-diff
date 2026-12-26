//! The newest database, built in the work folder and waiting to be judged.

mod reuse;

use std::cell::RefCell;
use std::path::PathBuf;

use gamedata::cdn::FileEntry;
use gamedata::DbMeta;
use gamedata_builder::database::{build_database, Options, Report};
use gamedata_builder::model::Patch;
use gamedata_builder::paths::safe_join;
use gamedata_builder::typical::Sources;

pub use reuse::{cache_key, ReusingSource};

use crate::state::{IconCache, TableMemory};
use crate::{draft, files, typical, Env, Result};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IconCount {
    pub total: usize,
    pub downloaded: usize,
    pub reused: usize,
}

pub struct Candidate {
    pub folder: PathBuf,
    pub patch: String,
    pub files: Vec<FileEntry>,
    pub meta: DbMeta,
    pub warnings: Vec<String>,
    pub declared_items: Vec<u32>,
    pub icons: IconCount,
}

pub enum Built {
    Ready(Box<Candidate>),
    /// A database with an icon missing is never published.
    IconsMissing(Vec<String>),
}

// Every icon that arrived is kept in the site, whatever happens to this build: the next run
// fetches only what is still missing.
fn keep_icons(
    env: &Env,
    report: &Report,
    folder: &std::path::Path,
    stamp: &str,
    cache: &mut IconCache,
) -> Result<usize> {
    let mut kept = 0;
    for icon in &report.icon_files {
        let path = safe_join(folder, &icon.rel)?;
        if !path.is_file() {
            continue;
        }
        let bytes = files::read(&path)?;
        let file = FileEntry { path: icon.rel.clone(), sha256: files::sha256(&bytes), size: bytes.len() as u64 };
        env.site.add(folder, std::slice::from_ref(&file))?;
        cache.insert(cache_key(&icon.url, stamp), file.sha256);
        kept += 1;
    }
    cache.keep_stamp(stamp);
    Ok(kept)
}

/// Builds the database of `patch`, taking from the site the icons and the tables of usual builds and
/// of pairs it already has, as far as they still stand: `table_id` names the code that works them out.
/// `asked` gets the source files the build asked for, also when it fails.
pub fn build(
    env: &Env,
    patch: &Patch,
    table_id: &str,
    cache: &mut IconCache,
    (table, pairs): (&mut Option<TableMemory>, &mut Option<TableMemory>),
    asked: &mut Vec<String>,
) -> Result<Built> {
    let folder = env.work.join("candidate");
    files::empty_dir(&folder)?;
    let source = ReusingSource::new(env.network, &env.site, cache, patch);
    let (made, paired) = (RefCell::new(None), RefCell::new(None));
    let (known, known_pairs) = (table.as_ref(), pairs.as_ref());
    let usual = |files: &Sources| {
        let (bytes, memory) = typical::reused(env, table_id, known, files)?;
        made.replace(Some(memory));
        Ok(bytes)
    };
    let every_pair = |files: &Sources, usual: &[u8]| {
        let (bytes, memory) = draft::reused(env, table_id, known_pairs, files, usual)?;
        paired.replace(Some(memory));
        Ok(bytes)
    };
    let options = Options { out: &folder, icons: true, typical: &usual, draft: &every_pair };
    let built = build_database(&source, &options, env.progress);
    // Remembered also when the rest of the build fails: the next one starts from here.
    if let Some(memory) = made.take() {
        *table = Some(memory);
    }
    if let Some(memory) = paired.take() {
        *pairs = Some(memory);
    }
    let (downloaded, reused) = source.counts();
    *asked = source.into_asked();
    let report = built?;
    let total = keep_icons(env, &report, &folder, &patch.stamp, cache)?;
    if !report.failures.is_empty() {
        return Ok(Built::IconsMissing(report.failures));
    }
    Ok(Built::Ready(Box::new(Candidate {
        files: files::list(&folder)?,
        folder,
        patch: report.meta.version.clone(),
        meta: report.meta,
        warnings: report.warnings,
        declared_items: report.declared_items,
        icons: IconCount { total, downloaded, reused },
    })))
}
