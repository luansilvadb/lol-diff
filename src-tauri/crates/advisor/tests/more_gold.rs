//! With the same next item and nothing bought, more gold only adds to what to buy now or joins
//! what was there into something made of it.

mod common;

#[path = "more_gold/rule.rs"]
mod rule;

use advisor::{advise, parallel, Advice, Catalog, Config, Kind, Owned, Request};
use common::*;
use gamedata::gear::Gear;
use rule::{fickle, is_traded, whim};

const STEP: usize = 50;
const THREADS: usize = 4;

fn real() -> Option<Catalog> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/gear/gear.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        eprintln!("skipped: no sheets in src-tauri/target");
        return None;
    };
    let gear: Gear = serde_json::from_str(&text).expect("gear.json is a Gear");
    Some(Catalog::new(&gear.items))
}

fn of(catalog: &Catalog, kind: Kind) -> Vec<u32> {
    let made = catalog.iter().filter(|item| !item.from.is_empty());
    made.filter(|item| item.kind == kind)
        .map(|item| item.id)
        .collect()
}

fn alone() -> Config {
    Config {
        threads: 1,
        budget: 300,
        candidates: 6,
        ..Config::default()
    }
}

/// The path without the stop at the basic pair.
fn next(advice: &Advice) -> Option<u32> {
    advice.order.iter().copied().find(|&id| id != BOOTS)
}

/// What goes wrong with `target` alone as the gold goes from nothing to its price.
fn sweep(catalog: &Catalog, target: u32) -> Vec<String> {
    let mut wrong = Vec::new();
    for mind in 0..2 {
        let price = catalog.price(target) as usize;
        let mut asked = Request {
            candidates: Some(vec![target]),
            ..request(9.0, 0.0, 1.0)
        };
        asked.player.ranged = true;
        let mut before: Vec<u32> = Vec::new();
        for gold in (0..price).step_by(STEP).chain([price]) {
            asked.player.gold = gold as f64;
            let judge = fickle(catalog, mind * 1000 + gold as u64);
            let answer = advise(catalog, &judge, &asked, &alone());
            let now = answer.shop.buy;
            if is_traded(catalog, &before, &now) || (gold == price && now != [target]) {
                wrong.push(format!("{target} at {gold}: {before:?} -> {now:?}"));
            }
            before = now;
            asked.previous = Some(answer.previous);
        }
    }
    wrong
}

#[test]
fn more_gold_never_trades_a_part_for_another_in_any_big_item() {
    let Some(catalog) = real() else { return };
    let big = of(&catalog, Kind::Finished);
    assert!(big.len() > 80, "{} big items", big.len());
    let wrong = parallel::map(THREADS, &big, |&id| sweep(&catalog, id)).concat();
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

/// A match where anything happens but a purchase.
fn eventful(catalog: &Catalog, seed: u64) -> Vec<String> {
    let dice = |what: u64, n: usize| whim(seed * 1000 + what, n as u64) as usize;
    let big = of(catalog, Kind::Finished);
    let mut pool: Vec<u32> = (0..7).map(|n| big[dice(n, big.len())]).collect();
    pool.extend(of(catalog, Kind::Boots));
    let mut asked = Request {
        candidates: Some(pool.clone()),
        ..request(9.0, 0.0, 1.0)
    };
    asked.player.ranged = true;
    // Something in the bag already: a start, a few finished items, a loose part of the first one.
    let part = catalog
        .get(pool[0])
        .map(|item| item.from.clone())
        .unwrap_or_default();
    let start = catalog
        .iter()
        .filter(|item| item.kind == Kind::Starter)
        .map(|item| item.id);
    let held = big
        .iter()
        .copied()
        .skip(dice(20, big.len()))
        .take(dice(21, 5));
    let held = start
        .take(1)
        .chain(held)
        .chain(part.into_iter().take(dice(22, 3)));
    asked.player.owned = held.map(|id| Owned { id, since: 5.0 }).collect();
    let mut last: Option<Advice> = None;
    let mut wrong = Vec::new();
    for step in 0..24 {
        asked.player.minute += 0.5;
        asked.player.gold += 50.0 + 50.0 * dice(100 + step, 6) as f64;
        match dice(200 + step, 6) {
            0 => asked.situation.enemy_items += 1,
            1 => asked.situation.towers_down += 1,
            2 => asked.situation.gold_lead += 2000.0 - 4000.0 * dice(300 + step, 2) as f64,
            _ => {}
        }
        let judge = fickle(catalog, seed * 100 + step);
        let now = advise(catalog, &judge, &asked, &alone());
        if let Some(last) = last.filter(|last| next(last) == next(&now)) {
            let (before, now) = (last.shop.buy, &now.shop.buy);
            if is_traded(catalog, &before, now) {
                wrong.push(format!("{seed} at step {step}: {before:?} -> {now:?}"));
            }
        }
        asked.previous = Some(now.previous.clone());
        last = Some(now);
    }
    wrong
}

#[test]
fn nothing_that_happens_trades_a_part_while_the_next_item_is_the_same() {
    let Some(catalog) = real() else { return };
    let seeds: Vec<u64> = (0..40).collect();
    let wrong = parallel::map(THREADS, &seeds, |&seed| eventful(&catalog, seed)).concat();
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
