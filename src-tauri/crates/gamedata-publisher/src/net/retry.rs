//! Another try for a request that failed: one reset connection among a thousand downloads must
//! not put a publication off until the next run.

use std::time::Duration;

use gamedata_builder::source::Source;
use gamedata_builder::{Error, Result};

use super::Network;
use crate::limits::ATTEMPTS;

pub struct Retrying<N> {
    inner: N,
    /// Before the second attempt; twice that before the third.
    pause: Duration,
}

impl<N: Network> Retrying<N> {
    pub fn new(inner: N, pause: Duration) -> Self {
        Self { inner, pause }
    }

    fn attempt<T>(&self, request: impl Fn() -> Result<T>) -> Result<T> {
        let mut tried = 1;
        loop {
            match request() {
                Err(Error::Source { .. }) if tried < ATTEMPTS => std::thread::sleep(self.pause * tried),
                answer => return answer,
            }
            tried += 1;
        }
    }
}

impl<N: Network> Source for Retrying<N> {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        self.attempt(|| self.inner.get(url))
    }
}

impl<N: Network> Network for Retrying<N> {
    fn validator(&self, url: &str) -> Result<Option<String>> {
        self.attempt(|| self.inner.validator(url))
    }
}
