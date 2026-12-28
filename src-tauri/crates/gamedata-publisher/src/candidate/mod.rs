//! The newest database, built in the work folder and waiting to be judged.

mod reuse;

use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;

use gamedata::cdn::FileEntry;
use gamedata::DbMeta;
use gamedata_builder::database::{build_database_reviewed, Options, Report};
use gamedata_builder::model::Patch;
use gamedata_builder::paths::safe_join;
use gamedata_builder::review::Draft;
use gamedata_builder::typical::Sources;

pub use reuse::{cache_key, ReusingSource};

use crate::proof::{self, Previous, Reviewed};
use crate::state::{IconCache, TableMemory};
use crate::{files, typical, Env, Result};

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
    /// What the proof of the sheets did, or why it did not run.
    pub reviewed: std::result::Result<Reviewed, String>,
    /// As `Proving::same_reading`.
    pub same_reading: bool,
}

/// What the new sheets are proved against.
#[derive(Clone, Copy)]
pub struct Proving<'a> {
    /// None before the first publication.
    pub previous: Option<&'a Previous<'a>>,
    /// The builder is the one that read the published database.
    pub same_reading: bool,
}

fn caught<T>(run: impl FnOnce() -> std::result::Result<T, String>) -> std::result::Result<T, String> {
    catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|panic| {
        let text = panic.downcast_ref::<&str>().map(ToString::to_string);
        let said = text.or_else(|| panic.downcast_ref::<String>().cloned()).unwrap_or_default();
        Err(format!("it panicked: {said}"))
    })
}

// The proof never holds a database: one it fails on goes out as it was built, with what the
// published sheets remember.
fn proved(proving: Proving, mut draft: Draft) -> std::result::Result<Reviewed, String> {
    let done = caught(|| proof::review(proving.previous, &mut draft, proving.same_reading));
    let (Err(why), Some(previous)) = (&done, proving.previous) else { return done };
    let carried = caught(|| proof::carry(previous, &mut draft).map_err(|e| e.to_string()));
    match carried {
        Ok(()) => done,
        Err(lost) => Err(format!("{why}; what was remembered of the sheets was lost too: {lost}")),
    }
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

/// Builds the database of `patch`, taking from the site the icons and the table of usual builds it
/// already has, as far as they still stand: `table_id` names the code that works the table out.
/// `asked` gets the source files the build asked for, also when it fails.
pub fn build(
    env: &Env,
    patch: &Patch,
    table_id: &str,
    cache: &mut IconCache,
    table: &mut Option<TableMemory>,
    proving: Proving,
    asked: &mut Vec<String>,
) -> Result<Built> {
    let folder = env.work.join("candidate");
    files::empty_dir(&folder)?;
    let source = ReusingSource::new(env.network, &env.site, cache, patch);
    let made = RefCell::new(None);
    let known = table.as_ref();
    let usual = |files: &Sources| {
        let (bytes, memory) = typical::reused(env, table_id, known, files)?;
        made.replace(Some(memory));
        Ok(bytes)
    };
    let options = Options { out: &folder, icons: true, typical: &usual };
    let verdict = RefCell::new(None);
    let review = |draft: Draft| {
        verdict.replace(Some(proved(proving, draft)));
    };
    let built = build_database_reviewed(&source, &options, env.progress, &review);
    // Remembered also when the rest of the build fails: the next one starts from here.
    if let Some(memory) = made.take() {
        *table = Some(memory);
    }
    let (downloaded, reused) = source.counts();
    *asked = source.into_asked();
    let report = built?;
    let reviewed = verdict.take().unwrap_or_else(|| Err("the builder never asked for it".to_string()));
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
        reviewed,
        same_reading: proving.same_reading,
    })))
}
