//! The real sheets, and champions drawn at random: the principles
//! must hold for whoever comes out, so nobody is picked to make them pass.

#![allow(dead_code)]

pub mod arena;
pub mod ask;
pub mod bags;
pub mod compare;
pub mod decided;
pub mod drawn;
pub mod keys;
pub mod matches;
pub mod measured;
pub mod mixes;
pub mod rules;
pub mod strengths;
pub mod tries;

use std::path::Path;
use std::sync::OnceLock;

use coach::{appraise_match, Config, Effort, Item, Lane, Match, Seat, Typical};
use fighters::Sheets;
use gamedata::gear::Gear;
use gamedata::{Champion, Kits};
use serde::de::DeserializeOwned;

pub struct World {
    pub champions: Vec<Champion>,
    pub sheets: Sheets,
    pub gear: Gear,
    /// Empty: nobody has usual builds, so whoever is given no items has none.
    pub typical: Typical,
}

fn read<T: DeserializeOwned>(path: &str) -> Option<T> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(path)).ok()?;
    Some(serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}")))
}

/// The sheets of the champions, to make other `Sheets` with.
pub fn kits() -> Option<Kits> {
    read("target/kits/kits.json")
}

/// Read once for all the tests of a file. The sheets are made by the builders and not kept with
/// the code: where nobody has made them there is nothing to test, and the test says so.
pub fn world() -> Option<&'static World> {
    static WORLD: OnceLock<Option<World>> = OnceLock::new();
    let world = WORLD.get_or_init(|| {
        let champions: Vec<Champion> = read("../resources/data/champions.json")?;
        let kits = kits()?;
        let gear: Gear = read("target/gear/gear.json")?;
        let sheets = Sheets::new(&champions, kits, gear.clone());
        Some(World {
            champions,
            sheets,
            gear,
            typical: Typical::default(),
        })
    });
    if world.is_none() {
        eprintln!("skipped: no sheets in src-tauri/target");
    }
    world.as_ref()
}

/// A small generator of numbers that are the same on every run.
pub struct Draw(u64);

impl Draw {
    pub fn new(seed: u64) -> Draw {
        Draw(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % count.max(1)
    }

    pub fn from<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len())]
    }
}

pub const LANES: [(Lane, &str); 5] = [
    (Lane::Top, "TOP"),
    (Lane::Jungle, "JUNGLE"),
    (Lane::Middle, "MIDDLE"),
    (Lane::Bottom, "BOTTOM"),
    (Lane::Support, "SUPPORT"),
];

/// Champions played in a lane in at least one game in a hundred that `keep` lets through.
pub fn played(world: &World, lane: &str, keep: impl Fn(&Champion) -> bool) -> Vec<String> {
    let rate = |c: &Champion| {
        let rates = c.position_rates.as_ref();
        rates.and_then(|r| r.get(lane).copied()).unwrap_or(0.0)
    };
    let all = world.champions.iter().filter(|c| rate(c) >= 1.0 && keep(c));
    all.map(|c| c.id.clone()).collect()
}

/// A team of champions of these lanes that `keep` lets through, whoever comes out.
pub fn team(world: &World, draw: &mut Draw, keep: impl Fn(&Champion) -> bool) -> Vec<Seat> {
    let seat = |&(lane, name): &(Lane, &str)| {
        let all = played(world, name, &keep);
        assert!(!all.is_empty(), "nobody fits in {name}");
        Seat::at(draw.from(&all), lane)
    };
    LANES.iter().map(seat).collect()
}

pub fn holding(ids: &[u32]) -> Option<Vec<Item>> {
    let items = ids.iter().map(|&id| Item { id, since: None });
    Some(items.collect())
}

/// A match in the middle game, everyone on average gold.
pub fn midgame(me: Seat, allies: Vec<Seat>, enemies: Vec<Seat>) -> Match {
    Match {
        minute: 18.0,
        me,
        allies,
        enemies,
        in_base: true,
        ..Match::default()
    }
}

/// Little work: the tests run without optimisations.
pub fn effort() -> Effort {
    Effort {
        planner: Config {
            budget: 1500,
            candidates: 8,
            boots_candidates: 2,
            finalists: 3,
            ..Config::default()
        },
        ..Effort::default()
    }
}

/// Seconds that having one of these items at once is worth in this match, with gold for it.
pub fn worth(world: &World, known: &Match, ids: &[u32]) -> Vec<f64> {
    let rich = Match {
        gold: Some(9000.0),
        in_base: true,
        ..known.clone()
    };
    let orders: Vec<Vec<u32>> = ids.iter().map(|&id| vec![id]).collect();
    appraise_match(&world.sheets, &world.typical, &rich, &effort(), &orders)
        .expect("my champion has a sheet")
}
