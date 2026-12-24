//! Several requests at a time, for data that is one file per record.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::OnceLock;

use super::Source;
use crate::Result;

/// The bytes behind every URL, in their order. After a failure no further request is started:
/// with the network down, each of them would wait for its own time-out.
pub(crate) fn get_all(source: &dyn Source, urls: &[String], at_once: usize) -> Result<Vec<Vec<u8>>> {
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let answers: Vec<OnceLock<Result<Vec<u8>>>> = urls.iter().map(|_| OnceLock::new()).collect();
    let worker = || {
        while !failed.load(Ordering::SeqCst) {
            let at = next.fetch_add(1, Ordering::SeqCst);
            let Some((url, answer)) = urls.get(at).zip(answers.get(at)) else { break };
            let got = source.get(url);
            if got.is_err() {
                failed.store(true, Ordering::SeqCst);
            }
            // Each slot is taken by one worker only, so it is always free.
            let _ = answer.set(got);
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..at_once.min(urls.len()) {
            scope.spawn(worker);
        }
    });
    // Slots left empty only follow a failure, which this returns.
    answers.into_iter().filter_map(OnceLock::into_inner).collect()
}
