//! The table of usual builds (typical.json): what `coach` finds each champion buys in each lane,
//! once everyone buys the best they can. The app shows it before its own answer is ready, and takes
//! from it whatever nobody knows of the other players.

use coach::{generate, Progress, ROUNDS};
use fighters::Sheets;
use gamedata::gear::Gear;
use gamedata::Champion;

use crate::Result;

/// The files the table is worked out from, as they are written: the same ones give the same table.
#[derive(Clone, Copy)]
pub struct Sources<'a> {
    pub champions: &'a [u8],
    pub kits: &'a [u8],
    pub gear: &'a [u8],
}

/// How many threads to work with: past a dozen or so they only wait for each other, and whoever
/// builds a database at their own computer goes on using it; a small machine gives all it has.
pub fn threads() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    cores.min(cores.div_ceil(2).max(4))
}

/// Works the table out, which takes minutes.
pub fn make(files: &Sources, threads: usize, progress: &(dyn Fn(&str) + Sync)) -> Result<Vec<u8>> {
    let champions: Vec<Champion> = serde_json::from_slice(files.champions)?;
    let gear: Gear = serde_json::from_slice(files.gear)?;
    let sheets = Sheets::new(&champions, serde_json::from_slice(files.kits)?, gear.clone());
    let mut report = |Progress { round, changed, total }: Progress| {
        progress(&format!("usual builds, round {round}: {changed} of {total} start differently"));
    };
    let table = generate(&sheets, &gear, threads, ROUNDS, &mut report);
    Ok(serde_json::to_vec(&table)?)
}
