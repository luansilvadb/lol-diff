//! Counts `Usage`, from the same counts as the lists.

use std::collections::BTreeMap;

use super::count::{self, Counted};
use super::keys::{self, Ranked};
use super::lanes::{by_lane, ByLane};
use super::outset::{self, Begun};
use super::table::Tested;
use super::usage::{Shares, Usage};

/// Shares are told in this many parts.
const PARTS: u64 = 1000;

fn share(times: u32, matches: u32) -> u32 {
    let matches = u64::from(matches.max(1));
    ((u64::from(times) * PARTS + matches / 2) / matches) as u32
}

/// The counts by lane as the lists were made from them: a lane with its own, and all together.
fn lanes<Of: Default + Clone>(
    counted: &BTreeMap<String, Of>,
    sums: super::lanes::Sums<Of>,
) -> ByLane<Of> {
    by_lane(counted, sums, |of, _| of.clone())
}

fn each<Of>(all: &ByLane<Of>) -> impl Iterator<Item = (&str, &str, &Of)> {
    let champions = all.iter();
    champions.flat_map(|(champion, lanes)| {
        let lanes = lanes.iter();
        lanes.map(move |(lane, of)| (champion.as_str(), lane.as_str(), of))
    })
}

fn at<'u>(out: &'u mut ByLane<Usage>, champion: &str, lane: &str) -> &'u mut Usage {
    let lanes = out.entry(champion.to_string()).or_default();
    lanes.entry(lane.to_string()).or_default()
}

/// What the lists let through, with how often.
fn of_items(table: &Tested, counted: &Counted, out: &mut ByLane<Usage>, kinds: Kinds) {
    for (champion, lane, of) in each(&lanes(counted, (|of| of.0, count::add))) {
        let Some(tried) = table.champions.get(champion).and_then(|all| all.get(lane)) else {
            continue;
        };
        let (matches, items, runes, spells, first, second) = of;
        let times = |all: &BTreeMap<u32, u32>, id: &u32| {
            share(all.get(id).copied().unwrap_or(0), *matches)
        };
        let listed = |ids: &[u32], all: &BTreeMap<u32, u32>| {
            ids.iter().map(|id| times(all, id)).collect::<Vec<u32>>()
        };
        let named = |ids: &mut dyn Iterator<Item = u32>, all: &BTreeMap<u32, u32>| -> Shares {
            ids.map(|id| (id, times(all, &id))).collect()
        };
        let usage = at(out, champion, lane);
        usage.items = listed(&tried.items, items);
        usage.first = listed(&tried.first, first);
        usage.second = listed(&tried.second, second);
        let worn = kinds.boots.iter().filter(|id| !tried.unworn.contains(id));
        usage.boots = named(&mut worn.copied(), items);
        // A pair that is new to everyone was not left unworn, and has nothing to prove.
        usage.boots.retain(|_, share| *share > 0);
        let keystones = tried.runes.iter().filter(|id| kinds.keystones.contains(id));
        usage.keystones = named(&mut keystones.copied(), runes);
        usage.spells = named(&mut tried.spells.iter().copied(), spells);
    }
}

fn of_keys(table: &Tested, ranked: &Ranked, out: &mut ByLane<Usage>) {
    for (champion, lane, of) in each(&lanes(ranked, (|of| of.0, keys::add))) {
        let Some(tried) = table.skills.get(champion).and_then(|all| all.get(lane)) else {
            continue;
        };
        let (_, _, pairs, _) = of;
        let all: u32 = pairs.values().sum();
        let found = tried.pairs.iter().map(|&pair| {
            let times = pairs.get(&pair).copied().unwrap_or(0);
            (pair, share(times, all))
        });
        at(out, champion, lane).pairs = found.collect();
    }
}

fn of_outset(table: &Tested, begun: &Begun, out: &mut ByLane<Usage>) {
    for (champion, lane, of) in each(&lanes(begun, (|of| of.0, outset::add))) {
        let Some(tried) = table.outset.get(champion).and_then(|all| all.get(lane)) else {
            continue;
        };
        let (matches, bought, shards) = of;
        let usage = at(out, champion, lane);
        let begins = tried.items.iter().map(|&id| {
            let times = bought.get(&id).copied().unwrap_or(0);
            (id, share(times, *matches))
        });
        usage.begins = begins.collect();
        let counted: BTreeMap<u32, u32> = shards
            .iter()
            .filter_map(|(text, &times)| Some((outset::code(outset::three(text)?), times)))
            .collect();
        let found = tried.shards.iter().map(|&three| {
            let code = outset::code(three);
            let times = counted.get(&code).copied().unwrap_or(0);
            (code, share(times, *matches))
        });
        usage.shards = found.collect();
    }
}

/// The ids that are told apart in the counts only by what they are.
#[derive(Clone, Copy)]
pub struct Kinds<'k> {
    pub keystones: &'k [u32],
    pub boots: &'k [u32],
}

/// How often each thing of the lists of `table` was tried, by the same names.
pub fn usage(
    table: &Tested,
    (counted, ranked, begun): (&Counted, &Ranked, &Begun),
    kinds: Kinds,
) -> ByLane<Usage> {
    let mut out = ByLane::new();
    of_items(table, counted, &mut out, kinds);
    of_keys(table, ranked, &mut out);
    of_outset(table, begun, &mut out);
    out
}
