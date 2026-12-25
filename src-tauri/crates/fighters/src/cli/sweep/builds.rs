//! Six items, a page of runes and two spells at once: whether the fighter is still a possible one,
//! and what the simulator's limits leave out of it.

use std::collections::BTreeMap;

use fighters::{prepare, Sheets};
use serde_json::{json, Value};

use super::run::{person, shared};
use super::{finished, measure};

/// Builds tried in the hands of each champion.
const TRIED: usize = 40;
const HELD: usize = 6;

pub fn whole(sheets: &Sheets) -> Value {
    let items = finished(sheets);
    let mut runes: Vec<u32> = sheets.runes().map(|rune| rune.id).collect();
    runes.sort_unstable();
    let mut champions: Vec<&str> = sheets.champions().map(|champion| champion.id.as_str()).collect();
    champions.sort_unstable();
    let numbered: Vec<(usize, &str)> = champions.into_iter().enumerate().collect();
    let done = shared(&numbered, |(n, champion)| {
        let mut person = person(champion, 18);
        // Steps that share no divisor with the lists walk all of them without luck being involved.
        person.runes = (0..HELD).filter_map(|k| runes.get((n * 5 + k * 11) % runes.len()).copied()).collect();
        person.spells = vec![4, 14];
        let Some(prepared) = prepare(sheets, &person) else { return (Vec::new(), Vec::new()) };
        let (mut wrong, mut dropped) = (Vec::new(), Vec::new());
        for build in 0..TRIED {
            let held: Vec<(u32, f64)> = (0..HELD)
                .filter_map(|k| items.get((n * 7 + build * 13 + k * 29) % items.len()))
                .map(|item| (item.id, 0.0))
                .collect();
            let (fighter, origins) = prepared.explained(&held);
            if let Err(why) = measure::of(&fighter) {
                wrong.push(format!("{champion} with {held:?}: {why}"));
            }
            dropped.push(origins.dropped);
        }
        (wrong, dropped)
    });
    let mut wrong: Vec<String> = Vec::new();
    let mut what: BTreeMap<String, u32> = BTreeMap::new();
    let (mut tried, mut short) = (0, 0);
    for (its, dropped) in done {
        wrong.extend(its);
        tried += dropped.len();
        for gone in dropped {
            short += usize::from(!gone.is_empty());
            gone.iter().for_each(|left| *what.entry(format!("{}: {}", left.from, left.what)).or_default() += 1);
        }
    }
    println!("{tried} whole builds, {} impossible, {short} past the simulator's limits", wrong.len());
    wrong.iter().take(20).for_each(|line| println!("  {line}"));
    json!({ "tried": tried, "impossible": wrong, "past_the_limits": short, "dropped": what })
}
