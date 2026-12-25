//! `with` runs thousands of times for each recommendation. Run it optimized to see the figure:
//! `cargo test --release -p fighters --test speed -- --nocapture`.

mod common;

use std::hint::black_box;
use std::time::Instant;

use common::{item, person, sheets};
use fighters::{prepare, Person};

/// Microseconds for a full build, on the machine this was written on: 10 were asked for.
const ASKED: f64 = 10.0;

#[test]
fn a_build_takes_a_few_microseconds() {
    let builds = [
        (
            "Jinx",
            [
                "Berserker's Greaves",
                "Infinity Edge",
                "Lord Dominik's Regards",
                "Kraken Slayer",
                "Runaan's Hurricane",
                "Bloodthirster",
            ],
        ),
        (
            "Ahri",
            [
                "Sorcerer's Shoes",
                "Luden's Echo",
                "Rabadon's Deathcap",
                "Zhonya's Hourglass",
                "Shadowflame",
                "Liandry's Torment",
            ],
        ),
        (
            "Garen",
            ["Plated Steelcaps", "Trinity Force", "Black Cleaver", "Sterak's Gage", "Sunfire Aegis", "Heartsteel"],
        ),
        (
            "Soraka",
            [
                "Ionian Boots of Lucidity",
                "Moonstone Renewer",
                "Redemption",
                "Ardent Censer",
                "Mikael's Blessing",
                "Staff of Flowing Water",
            ],
        ),
    ];
    let sheets = sheets();
    for (champion, items) in builds {
        let person = Person { runes: vec![8010, 9111, 9104, 8299], spells: vec![4, 14], ..person(champion, 16) };
        let started = Instant::now();
        let prepared = prepare(sheets, &person).expect("a sheet");
        let preparing = started.elapsed().as_secs_f64() * 1e6;
        let held: Vec<(u32, f64)> = items.iter().map(|name| item(name)).collect();
        black_box(prepared.with(&held));
        // The best of a few rounds: the machine is doing other things.
        let round = || {
            let started = Instant::now();
            (0..500).for_each(|_| drop(black_box(prepared.with(black_box(&held)))));
            started.elapsed().as_secs_f64() * 1e6 / 500.0
        };
        let each = (0..8).map(|_| round()).fold(f64::MAX, f64::min);
        println!("{champion}: {each:.2} µs a build, {preparing:.0} µs to prepare");
        assert!(cfg!(debug_assertions) || each < ASKED, "{champion}: {each:.2} µs");
    }
}
