//! The network and the engine of the tests.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use gamedata_builder::source::Source;
use gamedata_builder::{Error, Result};
use gamedata_publisher::engine::{Engine, EngineReport};
use gamedata_publisher::files::sha256;
use gamedata_publisher::net::Network;

#[derive(Default)]
pub struct FakeNetwork {
    pub files: Mutex<HashMap<String, String>>,
    /// Every URL fetched.
    pub gets: Mutex<Vec<String>>,
    pub offline: Mutex<bool>,
    /// URLs containing this fail.
    pub broken: Mutex<Option<String>>,
    pub no_validators: Mutex<bool>,
}

impl FakeNetwork {
    fn reachable(&self, url: &str) -> Result<()> {
        let broken = self.broken.lock().unwrap().as_ref().is_some_and(|part| url.contains(part.as_str()));
        if *self.offline.lock().unwrap() || broken {
            return Err(Error::Source { url: url.into(), reason: "offline".into() });
        }
        Ok(())
    }
}

impl Source for FakeNetwork {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        self.gets.lock().unwrap().push(url.to_string());
        self.reachable(url)?;
        // The query only tells caches apart, as on the real host.
        let url = url.split_once('?').map_or(url, |(address, _)| address);
        // An icon is its file name behind the PNG signature: the same in every patch.
        if url.ends_with(".png") {
            let name = url.rsplit('/').next().unwrap_or_default();
            return Ok([b"\x89PNG\r\n\x1a\n".as_slice(), name.as_bytes()].concat());
        }
        let found = self.files.lock().unwrap().get(url).map(|text| text.clone().into_bytes());
        found.ok_or_else(|| Error::Source { url: url.into(), reason: "HTTP 404".into() })
    }
}

impl Network for FakeNetwork {
    fn validator(&self, url: &str) -> Result<Option<String>> {
        self.reachable(url)?;
        if *self.no_validators.lock().unwrap() {
            return Ok(None);
        }
        Ok(self.files.lock().unwrap().get(url).map(|text| sha256(text.as_bytes())))
    }
}

#[derive(Default)]
pub struct FakeEngine {
    /// What it answers; `same_percent` counts only when there is a published database.
    pub report: Mutex<EngineReport>,
    pub calls: Mutex<usize>,
}

impl Engine for FakeEngine {
    fn check(&self, candidate: &Path, published: Option<&Path>) -> gamedata_publisher::Result<EngineReport> {
        assert!(candidate.join("champions.json").is_file());
        *self.calls.lock().unwrap() += 1;
        let mut report = self.report.lock().unwrap().clone();
        match published {
            Some(folder) => assert!(folder.join("champions.json").is_file()),
            None => report.same_percent = None,
        }
        Ok(report)
    }
}
