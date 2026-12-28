//! A robot with a site in the Cargo target directory, a fake world and a clock moved by hand.

#![allow(dead_code, unused_imports)] // Each test file uses a part of it.

mod client;
mod fakes;
mod game;
mod listing;
#[path = "../../../engine/tests/common/made_up.rs"]
mod made_up;
mod optional;
mod record;
mod sample;
mod slim;
mod world;

use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gamedata::cdn::{format_dir, Index, Manifest};
use gamedata_publisher::commands::{approve, check, rollback, Ids};
use gamedata_publisher::report::{Outcome, Report};
use gamedata_publisher::site::Site;
use gamedata_publisher::state::State;
use gamedata_publisher::{Env, Result};

use client::champion_base;
pub use client::*;
pub use fakes::{FakeEngine, FakeNetwork, FakeTable};
pub use game::*;
use listing::listings;
use record::record_file;

const HOST: &str = "https://raw.communitydragon.org";
pub use sample::Sample;
pub use slim::Slim;
pub use world::World;

pub struct Robot {
    pub folder: PathBuf,
    pub network: FakeNetwork,
    pub engine: FakeEngine,
    pub table: FakeTable,
    pub now: Cell<SystemTime>,
    pub world: World,
    pub ids: Ids,
}

pub fn folder(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

impl Robot {
    pub fn new(name: &str) -> Self {
        let mut robot = Self {
            folder: folder(name),
            network: FakeNetwork::default(),
            engine: FakeEngine::default(),
            table: FakeTable::default(),
            now: Cell::new(UNIX_EPOCH + Duration::from_secs(1_800_000_000)),
            world: World::new(),
            ids: Ids { builder: "builder-1".into(), checker: "checks-1".into(), table: "coach-1".into() },
        };
        robot.engine.report.get_mut().unwrap().same_percent = Some(100.0);
        robot.edit(|_| {});
        robot
    }

    /// Changes the world and what the network serves.
    pub fn edit(&mut self, change: impl FnOnce(&mut World)) {
        change(&mut self.world);
        *self.network.files.get_mut().unwrap() = self.world.files();
    }

    /// Changes the served files as a new export of the patch would, until the next `edit`: the
    /// lists of the folders tell of the change.
    pub fn export(&mut self, change: impl FnOnce(&mut HashMap<String, String>)) {
        let patch = self.world.patch().to_string();
        let files = self.network.files.get_mut().unwrap();
        change(files);
        files.retain(|url, _| !url.contains("/json/"));
        let lists = listings(&patch, files);
        files.extend(lists);
    }

    /// A source that arrives and is not what the builder reads, until the next `edit`. `file` is
    /// the end of its address.
    pub fn garble(&mut self, file: &str, text: &str) {
        let end = format!("/{file}");
        self.export(|files| {
            let url = files.keys().find(|url| url.ends_with(&end)).unwrap_or_else(|| panic!("no source {file}"));
            files.insert(url.clone(), text.into());
        });
    }

    pub fn site(&self) -> Site {
        Site::new(self.folder.join("site"))
    }

    /// A path in the site's folder of this format.
    pub fn in_data(&self, path: &str) -> PathBuf {
        self.site().join(&format!("{}/{path}", format_dir()))
    }

    fn env(&self) -> Env<'_> {
        Env {
            site: self.site(),
            work: self.folder.join("work"),
            network: &self.network,
            engine: &self.engine,
            table: &self.table,
            now: self.now.get(),
            progress: &|_| {},
        }
    }

    pub fn try_check(&self) -> Result<Report> {
        self.network.gets.lock().unwrap().clear();
        check(&self.env(), &self.ids)
    }

    pub fn check(&self) -> Outcome {
        self.try_check().unwrap().outcome
    }

    pub fn approve(&self) -> Result<Report> {
        approve(&self.env())
    }

    pub fn rollback(&self, to: Option<u32>) -> Result<Report> {
        rollback(&self.env(), to)
    }

    pub fn later(&self, hours: u64) {
        self.now.set(self.now.get() + Duration::from_secs(hours * 3600));
    }

    pub fn icons_fetched(&self) -> usize {
        let png = |url: &&String| url.split('?').next().is_some_and(|address| address.ends_with(".png"));
        self.network.gets.lock().unwrap().iter().filter(png).count()
    }

    pub fn index(&self) -> Index {
        self.site().index().unwrap().expect("an index")
    }

    pub fn manifest(&self, release: u32) -> Manifest {
        self.site().manifest(release).unwrap()
    }

    pub fn state(&self) -> State {
        State::load(&self.site(), &mut Vec::new()).unwrap()
    }

    pub fn codes(&self) -> Vec<String> {
        let held = self.index().held.map(|held| held.reasons).unwrap_or_default();
        held.into_iter().map(|reason| reason.code).collect()
    }

    /// The bytes of one file of a release.
    pub fn stored(&self, release: u32, path: &str) -> String {
        let manifest = self.manifest(release);
        let file = manifest.files.iter().find(|file| file.path == path).unwrap();
        std::fs::read_to_string(self.site().blob(file)).unwrap()
    }
}
