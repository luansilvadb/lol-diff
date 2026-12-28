//! Makes the table from how many matches had each thing.

use std::collections::BTreeMap;

use super::choices::Choices;
use super::lanes::ByLane;
use super::mixed::{mixed, Shelf};
use super::pairs::{Met, Together};
use super::table::{Enough, Tested, Tried, ALL};

/// Matches that had each thing, by id.
type Times = BTreeMap<u32, u32>;
/// The matches of a champion, and how many of them had each item, rune and summoner spell, and
/// each finished item as the first one of the match and as the second.
type Of = (u32, Times, Times, Times, Times, Times);

/// What was counted, each under `champion|LANE`.
pub type Counted = BTreeMap<String, Of>;

pub(super) fn add(sum: &mut Of, more: &Of) {
    sum.0 += more.0;
    let all = [&mut sum.1, &mut sum.2, &mut sum.3, &mut sum.4, &mut sum.5];
    let more = [&more.1, &more.2, &more.3, &more.4, &more.5];
    for (sum, more) in all.into_iter().zip(more) {
        for (&id, times) in more {
            *sum.entry(id).or_default() += times;
        }
    }
}

fn tried(of: &Of, (finished, boots): (&[u32], &[u32]), enough: &Enough) -> Tried {
    let (matches, items, runes, spells, first, second) = of;
    let often = |times: u32| enough.often(times, *matches);
    let list = |all: &Times| -> Vec<u32> {
        let all = all.iter().filter(|(_, &times)| often(times));
        all.map(|(&id, _)| id).collect()
    };
    let large = |all: &Times| -> Vec<u32> {
        let all = list(all).into_iter();
        all.filter(|id| finished.contains(id)).collect()
    };
    let worn = |id: &u32| often(items.get(id).copied().unwrap_or(0));
    Tried {
        items: large(items),
        first: large(first),
        second: large(second),
        runes: list(runes),
        spells: list(spells),
        unworn: boots.iter().copied().filter(|id| !worn(id)).collect(),
        ..Tried::default()
    }
}

/// The lane whose quest keeps the boots in a place of their own, out of the inventory a match ends
/// with, and so out of `Together`.
const UNSEEN_BOOTS: &str = "BOTTOM";

/// `finished` and `boots` are the ids of the items the table is about. A lane that `together` says
/// nothing of had no pairs counted, and refuses none.
pub fn count(counted: &Counted, together: &Together, finished: &[u32], boots: &[u32]) -> Tested {
    let enough = Enough::default();
    let everywhere = |id: &u32| -> u32 {
        let times = counted.values().filter_map(|of| of.1.get(id));
        times.sum()
    };
    let is_new = |id: &&u32| everywhere(id) < enough.known;
    let boots: Vec<u32> = boots.iter().filter(|id| !is_new(id)).copied().collect();
    let new: Vec<u32> = finished.iter().filter(is_new).copied().collect();
    let about = (finished, boots.as_slice());
    let mut champions: ByLane<Tried> = ByLane::new();
    let mut choices: ByLane<Choices> = ByLane::new();
    let mut whole: BTreeMap<&str, Of> = BTreeMap::new();
    for (key, of) in counted {
        let Some((champion, lane)) = key.split_once('|') else {
            continue;
        };
        add(whole.entry(champion).or_default(), of);
        if of.0 >= enough.lane {
            let mut tried = tried(of, about, &enough);
            if let Some(met) = together.get(key) {
                let seen = if lane == UNSEEN_BOOTS {
                    &[][..]
                } else {
                    &boots
                };
                let shelf = Shelf {
                    finished,
                    new: &new,
                    boots: seen,
                };
                let found = mixed(&Met(met), &mut tried, shelf, &enough);
                let lanes = choices.entry(champion.to_string()).or_default();
                lanes.insert(lane.to_string(), found);
            }
            let lanes = champions.entry(champion.to_string()).or_default();
            lanes.insert(lane.to_string(), tried);
        }
    }
    for (champion, of) in &whole {
        let lanes = champions.entry(champion.to_string()).or_default();
        lanes.insert(ALL.to_string(), tried(of, about, &enough));
    }
    Tested {
        players: counted.values().map(|of| of.0).sum(),
        enough,
        new,
        champions,
        choices,
        ..Tested::default()
    }
}
