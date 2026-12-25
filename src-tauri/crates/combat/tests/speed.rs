//! Speed, printed for the record. Run in release:
//! `cargo test --release -p combat --test speed -- --ignored --nocapture`

mod common;

use std::hint::black_box;
use std::time::Instant;

use combat::{simulate, Fighter, Scene};
use common::random::team;
use common::rng::Rng;

/// Pairs of random teams, the same on every run.
fn matches(size: usize, count: usize) -> Vec<(Vec<Fighter>, Vec<Fighter>)> {
    let mut rng = Rng::new(0x51EE_D000 + size as u64);
    (0..count)
        .map(|_| (team(&mut rng, size), team(&mut rng, size)))
        .collect()
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn speed() {
    for (scene, size) in [
        (Scene::Lane, 1),
        (Scene::Lane, 2),
        (Scene::Encounter, 1),
        (Scene::TeamFight, 5),
    ] {
        let set = matches(size, 200);
        let rounds = 50;
        let start = Instant::now();
        for _ in 0..rounds {
            for (mine, theirs) in &set {
                black_box(simulate(scene, black_box(mine), black_box(theirs)).ok());
            }
        }
        let each = start.elapsed().as_secs_f64() * 1e6 / (rounds * set.len()) as f64;
        println!("{scene:?} {size}v{size}: {each:.1} µs per simulation");
    }
}
