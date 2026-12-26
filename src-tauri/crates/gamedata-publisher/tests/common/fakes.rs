//! The network, the engine and the maker of usual builds of the tests.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

use gamedata::ROLES;
use gamedata_builder::source::Source;
use gamedata_builder::typical::Sources;
use gamedata_builder::{Error, Result};
use gamedata_publisher::engine::{Engine, EngineReport};
use gamedata_publisher::files::sha256;
use gamedata_publisher::net::Network;
use gamedata_publisher::typical::TableMaker;
use serde_json::{json, Map, Value};

use super::pairs::alike;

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

/// Everyone buys the same in every lane, and the first champion stands for each.
#[derive(Default)]
pub struct FakeTable {
    pub calls: Mutex<usize>,
    /// Why it cannot be made.
    pub broken: Mutex<Option<String>>,
    /// Nobody buys anything.
    pub empty: Mutex<bool>,
    /// Only this lane gets builds.
    pub only: Mutex<Option<&'static str>>,
    /// Times the table of pairs was made.
    pub pairs: Mutex<usize>,
}

impl TableMaker for FakeTable {
    fn make(&self, files: &Sources, _: &(dyn Fn(&str) + Sync)) -> Result<Vec<u8>> {
        *self.calls.lock().unwrap() += 1;
        if let Some(reason) = self.broken.lock().unwrap().clone() {
            return Err(Error::Data(reason));
        }
        let read = |bytes: &[u8]| serde_json::from_slice::<Value>(bytes).unwrap();
        let (champions, gear) = (read(files.champions), read(files.gear));
        let ids: Vec<&str> = champions.as_array().unwrap().iter().map(|champion| champion["id"].as_str().unwrap()).collect();
        let item = &gear["items"][0]["id"];
        let order = if *self.empty.lock().unwrap() { json!([]) } else { json!([item]) };
        let build = json!({ "start": [item], "order": order, "runes": [], "shards": [], "spells": [] });
        let only = *self.only.lock().unwrap();
        let lanes = ROLES.iter().filter(|lane| only.is_none_or(|only| only == **lane));
        let lanes: Map<String, Value> = lanes.map(|lane| (lane.to_string(), build.clone())).collect();
        let builds: Map<String, Value> = ids.iter().map(|id| (id.to_string(), json!(lanes))).collect();
        let first = json!([{ "champion": ids.first(), "share": 1.0 }]);
        let cast: Map<String, Value> = ROLES.iter().map(|lane| (lane.to_string(), first.clone())).collect();
        Ok(json!({ "patch": gear["patch"], "cast": cast, "builds": builds, "ranks": {} }).to_string().into_bytes())
    }

    fn pairs(&self, _: &Sources, typical: &[u8]) -> Result<Vec<u8>> {
        *self.pairs.lock().unwrap() += 1;
        Ok(alike(&serde_json::from_slice(typical).unwrap()).to_string().into_bytes())
    }
}
