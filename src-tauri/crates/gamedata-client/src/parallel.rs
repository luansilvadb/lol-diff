//! The same work on many items, a few at a time, stopping at the first failure.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::thread;

use crate::limits::PARALLEL;
use crate::{Error, Result};

pub fn for_each<T: Sync>(items: &[T], work: impl Fn(&T) -> Result<()> + Sync) -> Result<()> {
    let next = AtomicUsize::new(0);
    let stop = AtomicBool::new(false);
    let failure: OnceLock<Error> = OnceLock::new();
    thread::scope(|scope| {
        for _ in 0..PARALLEL.min(items.len()) {
            scope.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    if let Err(error) = work(item) {
                        let _ = failure.set(error);
                        stop.store(true, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    failure.into_inner().map_or(Ok(()), Err)
}
