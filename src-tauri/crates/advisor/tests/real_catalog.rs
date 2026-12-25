//! Speed and sanity over a real `gear.json`, with a stand-in judge that reads stats and takes as
//! long as the fight calculator would. Not part of the suite:
//!
//! `cargo test -p advisor --release --test real_catalog -- --ignored --nocapture`
//!
//! `LOLDIFF_GEAR` points at another file and `JUDGE_US` sets the cost of one call.

mod common;

#[path = "real_catalog/stand_in.rs"]
mod stand_in;

use std::time::Instant;

use advisor::{advise, Catalog, Config, Lane, Owned, Request};
use gamedata::gear::Gear;
use stand_in::StandIn;

fn load() -> Gear {
    let path = std::env::var("LOLDIFF_GEAR").unwrap_or_else(|_| {
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/gear/gear.json").to_string()
    });
    let text = std::fs::read_to_string(&path).expect("gear.json is readable");
    serde_json::from_str(&text).expect("gear.json is a Gear")
}

/// Named states of a match: minute, gold in hand, pace of earnings and what is owned.
fn states() -> Vec<(&'static str, Request)> {
    let at = |minute: f64, gold: f64, owned: &[u32]| {
        let mut request = common::request(minute, gold, 1.0);
        request.player.lane = Lane::Middle;
        request.player.owned = owned
            .iter()
            .map(|&id| Owned {
                id,
                since: (minute - 6.0).max(0.0),
            })
            .collect();
        request
    };
    vec![
        ("start", at(0.0, 500.0, &[])),
        ("first trip", at(5.0, 1100.0, &[1056])),
        ("one item", at(14.0, 900.0, &[1056, 3020, 6655])),
        ("late", at(27.0, 2500.0, &[3020, 6655, 4645, 3089])),
    ]
}

fn names(catalog: &Catalog, ids: &[u32]) -> Vec<String> {
    ids.iter()
        .map(|&id| catalog.get(id).map_or(id.to_string(), |i| i.name.clone()))
        .collect()
}

#[test]
#[ignore = "benchmark over target/gear/gear.json"]
fn speed_over_the_real_catalog() {
    let gear = load();
    let catalog = Catalog::new(&gear.items);
    let micros = std::env::var("JUDGE_US")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50);
    let config = Config {
        threads: 8,
        ..Config::default()
    };
    for (kind, judge) in [
        ("mage", StandIn::mage(&gear, micros)),
        ("marksman", StandIn::marksman(&gear, micros)),
    ] {
        for (state, request) in states() {
            let begun = Instant::now();
            let advice = advise(&catalog, &judge, &request, &config);
            let fresh = begun.elapsed();
            let mut again = request.clone();
            again.previous = Some(advice.previous.clone());
            let begun = Instant::now();
            let kept = advise(&catalog, &judge, &again, &config);
            println!(
                "{kind} / {state}: {} calls, {fresh:?} at {micros} us; held: {} calls, {:?}",
                advice.calls,
                kept.calls,
                begun.elapsed()
            );
            println!("  path {:?}", names(&catalog, &advice.order));
            println!(
                "  buy {:?} (gain {:.2} s)",
                names(&catalog, &advice.shop.buy),
                advice.gain
            );
            let mut same = [0, 0];
            for factor in [0.8, 1.2] {
                let mut other = request.clone();
                other.player.gold *= factor;
                other.player.earned *= factor;
                let moved = advise(&catalog, &judge, &other, &config);
                let first = |order: &[u32]| order.iter().copied().find(|&id| id != common::BOOTS);
                same[0] += usize::from(first(&moved.order) == first(&advice.order));
                same[1] += usize::from(moved.shop.buy.first() == advice.shop.buy.first());
            }
            println!(
                "  with 20% less and more gold: first target same {}/2, first buy same {}/2",
                same[0], same[1]
            );
        }
    }
}
