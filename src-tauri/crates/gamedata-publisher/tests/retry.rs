//! A request is tried three times before it counts as failed.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use gamedata_builder::source::Source;
use gamedata_builder::{Error, Result};
use gamedata_publisher::net::{Network, Retrying};

/// Fails the first `failures` requests.
struct Flaky {
    failures: u32,
    asked: AtomicU32,
}

impl Source for Flaky {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        if self.asked.fetch_add(1, Ordering::SeqCst) < self.failures {
            return Err(Error::Source { url: url.into(), reason: "reset".into() });
        }
        Ok(b"ok".to_vec())
    }
}

impl Network for Flaky {
    fn validator(&self, url: &str) -> Result<Option<String>> {
        self.get(url).map(|_| None)
    }
}

fn flaky(failures: u32) -> Retrying<Flaky> {
    Retrying::new(Flaky { failures, asked: AtomicU32::new(0) }, Duration::ZERO)
}

#[test]
fn two_failures_are_outlived_and_three_are_not() {
    assert_eq!(flaky(2).get("u").unwrap(), b"ok");
    assert_eq!(flaky(2).validator("u").unwrap(), None);
    assert!(matches!(flaky(3).get("u"), Err(Error::Source { .. })));
    assert!(matches!(flaky(3).validator("u"), Err(Error::Source { .. })));
}
