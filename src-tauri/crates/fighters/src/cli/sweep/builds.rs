//! Six items, a page of runes and two spells at once: whether the fighter is still a possible one,
//! and what the simulator's limits leave out of it. Once with anything next to anything, to strain
//! it, and once with what the game lets a player hold.

use std::collections::BTreeMap;

use fighters::{prepare, Sheets};
use gamedata::gear::{Category, ItemSheet, RuneSheet};
use serde_json::{json, Value};

use super::run::{person, shared};
use super::{finished, measure};

/// Builds tried in the hands of each champion.
const TRIED: usize = 40;
const HELD: usize = 6;
/// Rows of the first tree a page takes one rune of each from, and of the second.
const ROWS: [u8; 4] = [0, 1, 2, 3];
const SECOND_ROWS: [u8; 2] = [1, 3];

pub fn whole(sheets: &Sheets) -> Value {
    json!({ "anything": tried(sheets, false), "allowed": tried(sheets, true) })
}

/// Steps that share no divisor with the lists walk all of them without luck being involved.
fn walk<T>(list: &[T], from: usize, step: usize) -> impl Iterator<Item = &T> {
    (0..list.len()).filter_map(move |k| list.get((from + k * step) % list.len()))
}

/// Four runes of a tree and two of another, one of each row.
fn page(runes: &[&RuneSheet], n: usize) -> Vec<u32> {
    let mut trees: Vec<u32> = runes.iter().map(|rune| rune.tree).collect();
    trees.dedup();
    let mut two = walk(&trees, n, 1);
    let mut picked = Vec::new();
    for rows in [&ROWS[..], &SECOND_ROWS] {
        let Some(tree) = two.next() else { break };
        for row in rows {
            let of_row: Vec<_> = runes.iter().filter(|rune| rune.tree == *tree && rune.row == *row).collect();
            picked.extend(walk(&of_row, n, 1).next().map(|rune| rune.id));
        }
    }
    picked
}

/// Whether the game sells `item` to somebody who holds `held`.
fn sold(item: &ItemSheet, held: &[&ItemSheet], ranged: bool) -> bool {
    let boots = |item: &ItemSheet| matches!(item.category, Category::Boots | Category::BootsUpgrade);
    let full = item.limits.iter().any(|limit| {
        let same = held.iter().flat_map(|other| &other.limits).filter(|other| other.group == limit.group).count();
        same >= limit.max as usize
    });
    let twice = held.iter().any(|other| other.id == item.id || boots(other) && boots(item));
    !full && !twice && (ranged || !item.ranged_only)
}

fn tried(sheets: &Sheets, allowed: bool) -> Value {
    let items = finished(sheets);
    let mut runes: Vec<&RuneSheet> = sheets.runes().collect();
    runes.sort_unstable_by_key(|rune| if allowed { (rune.tree, rune.id) } else { (0, rune.id) });
    let mut champions: Vec<(&str, bool)> = sheets
        .champions()
        .map(|champion| (champion.id.as_str(), champion.stats.get("attackrange").is_some_and(|far| *far > 300.0)))
        .collect();
    champions.sort_unstable();
    let numbered: Vec<(usize, (&str, bool))> = champions.into_iter().enumerate().collect();
    let done = shared(&numbered, |(n, (champion, ranged))| {
        let mut person = person(champion, 18);
        let any = || walk(&runes, n * 5, 11).take(HELD).map(|rune| rune.id).collect();
        person.runes = if allowed { page(&runes, *n) } else { any() };
        person.spells = vec![4, 14];
        let Some(prepared) = prepare(sheets, &person) else { return (Vec::new(), Vec::new()) };
        let (mut wrong, mut dropped) = (Vec::new(), Vec::new());
        for build in 0..TRIED {
            let mut bag: Vec<&ItemSheet> = Vec::new();
            for item in walk(&items, n * 7 + build * 13, 29) {
                if bag.len() < HELD && (!allowed || sold(item, &bag, *ranged)) {
                    bag.push(item);
                }
            }
            let held: Vec<(u32, f64)> = bag.iter().map(|item| (item.id, 0.0)).collect();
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
    let kind = if allowed { "the game allows" } else { "of anything" };
    println!("{tried} whole builds {kind}, {} impossible, {short} past the simulator's limits", wrong.len());
    wrong.iter().take(20).for_each(|line| println!("  {line}"));
    json!({ "tried": tried, "impossible": wrong, "past_the_limits": short, "dropped": what })
}
