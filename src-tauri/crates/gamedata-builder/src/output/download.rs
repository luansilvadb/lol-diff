//! The icons, several at a time.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use super::{color_key, write_file};
use crate::assemble::Download;
use crate::paths::safe_join;
use crate::source::Source;
use crate::Result;

const CONCURRENCY: usize = 16;

// A file that is already there is kept: a second run only fetches what is missing.
fn download(source: &dyn Source, out: &Path, file: &Download) -> Result<()> {
    let destination = safe_join(out, &file.rel)?;
    if destination.exists() {
        return Ok(());
    }
    let mut bytes = source.get(&file.url)?;
    if !file.rel.starts_with(color_key::RUNES) {
        bytes = color_key::drop_color_key(bytes);
    }
    write_file(&destination, &bytes)
}

/// Fetches every file into `out`, calling `on_tick(done, total)` after each one. Returns the
/// messages of the downloads that failed.
pub fn download_icons(
    source: &dyn Source,
    out: &Path,
    files: &[Download],
    on_tick: &(dyn Fn(usize, usize) + Sync),
) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let worker = || {
        while let Some(file) = files.get(next.fetch_add(1, Ordering::SeqCst)) {
            if let Err(e) = download(source, out, file) {
                failures.lock().unwrap_or_else(PoisonError::into_inner).push(e.to_string());
            }
            on_tick(done.fetch_add(1, Ordering::SeqCst) + 1, files.len());
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..CONCURRENCY {
            scope.spawn(worker);
        }
    });
    failures.into_inner().unwrap_or_else(PoisonError::into_inner)
}
