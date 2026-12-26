//! The one way these crates use threads: a map whose answers come back in the order asked.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::Builder;

/// `work` over `items` on this many threads at most.
pub fn map<T: Sync, R: Send>(threads: usize, items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = threads.min(items.len());
    if threads <= 1 {
        return items.iter().map(work).collect();
    }
    // Workers take one item at a time: some take far longer than others.
    let next = AtomicUsize::new(0);
    let run = || {
        let mut mine = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(at) else {
                return mine;
            };
            mine.push((at, work(item)));
        }
    };
    let mut done = std::thread::scope(|scope| {
        // A system with no thread left to give makes it slower, and nothing else.
        let start = |_| Builder::new().spawn_scoped(scope, run).ok();
        let workers: Vec<_> = (1..threads).filter_map(start).collect();
        let mut done = run();
        for worker in workers {
            match worker.join() {
                Ok(part) => done.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        done
    });
    done.sort_unstable_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, answer)| answer).collect()
}
