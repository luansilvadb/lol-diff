//! Everything a command takes from outside, so the tests can replace the clock, the network, the
//! engine and the maker of the table of usual builds.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use gamedata_builder::time::iso_millis;

use crate::engine::Engine;
use crate::net::Network;
use crate::site::Site;
use crate::typical::TableMaker;

pub struct Env<'a> {
    pub site: Site,
    /// Scratch space: the candidate and the published database are laid out in it.
    pub work: PathBuf,
    pub network: &'a dyn Network,
    pub engine: &'a dyn Engine,
    pub table: &'a dyn TableMaker,
    pub now: SystemTime,
    pub progress: &'a (dyn Fn(&str) + Sync),
}

impl Env<'_> {
    /// Seconds since 1970, as the state keeps times.
    pub fn seconds(&self) -> u64 {
        self.now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
    }

    /// The time as the published files write it.
    pub fn timestamp(&self) -> String {
        iso_millis(self.now)
    }
}
