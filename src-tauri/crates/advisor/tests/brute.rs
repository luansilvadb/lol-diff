//! The search against every possible path, on catalogs small enough to try them all.

mod common;

use advisor::{advise, appraise, Slots};
use common::*;

const ITEMS: [u32; 6] = [1, 2, 3, 4, 5, 6];
const BOOT_PAIRS: [u32; 2] = [3001, 3002];
/// Four items and boots.
const PLACES: usize = 5;

fn orders_of_items(chosen: &mut Vec<u32>, out: &mut Vec<Vec<u32>>) {
    if chosen.len() == PLACES - 1 {
        out.push(chosen.clone());
        return;
    }
    for id in ITEMS {
        if !chosen.contains(&id) {
            chosen.push(id);
            orders_of_items(chosen, out);
            chosen.pop();
        }
    }
}

/// Every order of four items with a pair of boots anywhere among them, with and without the
/// basic pair bought earlier.
fn every_order() -> Vec<Vec<u32>> {
    let mut items = Vec::new();
    orders_of_items(&mut Vec::new(), &mut items);
    let mut out = Vec::new();
    for order in &items {
        for pair in BOOT_PAIRS {
            for at in 0..PLACES {
                let mut shod = order.clone();
                shod.insert(at, pair);
                for early in 0..at {
                    let mut with_basic = shod.clone();
                    with_basic.insert(early, BOOTS);
                    out.push(with_basic);
                }
                out.push(shod);
            }
        }
    }
    out
}

/// The best path the rules allow: boots come by the third item unless putting them off is
/// clearly better, so brute force is held to the same as the search.
fn allowed_best(orders: &[Vec<u32>], gains: &[f64]) -> f64 {
    let (mut shod, mut late) = (f64::MIN, f64::MIN);
    for (order, &gain) in orders.iter().zip(gains) {
        let ahead = order.iter().take_while(|&&id| id < BOOTS).count();
        let side = if ahead <= 2 { &mut shod } else { &mut late };
        *side = side.max(gain);
    }
    if late > shod + (shod * 0.12).max(0.51) {
        late
    } else {
        shod
    }
}

#[test]
fn the_search_loses_little_against_brute_force() {
    let all = every_order();
    let (mut total, mut worst, mut exact) = (0.0, 0.0_f64, 0);
    let cases = 16;
    for seed in 1..=cases {
        let (catalog, judge) = drawn(seed);
        let mut asked = request(2.0 + (seed % 4) as f64 * 5.0, 500.0, 1.0);
        asked.player.slots = Slots {
            total: PLACES,
            boots_apart: false,
        };
        let advice = advise(&catalog, &judge, &asked, &config());
        let found = appraise(
            &catalog,
            &judge,
            &asked,
            &config(),
            std::slice::from_ref(&advice.order),
        );
        let gains = appraise(&catalog, &judge, &asked, &config(), &all);
        let best = allowed_best(&all, &gains);
        let loss = (best - found[0]).max(0.0) / best;
        total += loss;
        worst = worst.max(loss);
        exact += usize::from(loss < 1e-9);
    }
    let mean = total / cases as f64;
    println!(
        "{} orders tried; best found exactly in {exact} of {cases}; mean loss {:.3}%, worst {:.3}%",
        all.len(),
        mean * 100.0,
        worst * 100.0
    );
    assert!(mean < 0.01, "mean loss {mean}");
    assert!(worst < 0.04, "worst loss {worst}");
}
