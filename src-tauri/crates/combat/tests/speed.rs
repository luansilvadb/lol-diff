//! Speed and precision, printed for the record. Run in release:
//! `cargo test --release -p combat --test speed -- --ignored --nocapture`

mod common;

use std::hint::black_box;
use std::time::Instant;

use combat::{simulate, simulate_with_steps, Fighter, Scene};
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

/// Share of the sorted `errors` below which a share `q` of them lie.
fn quantile(errors: &[f64], q: f64) -> f64 {
    errors[(q * (errors.len() - 1) as f64) as usize]
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn precision_against_a_fine_grid() {
    for (scene, size) in [
        (Scene::Lane, 1),
        (Scene::Lane, 2),
        (Scene::Encounter, 1),
        (Scene::TeamFight, 5),
    ] {
        let (mut margins, mut gains, mut flipped) = (Vec::new(), Vec::new(), 0);
        for (mine, theirs) in matches(size, 400) {
            // What matters to a recommendation is how much a purchase changes the margin.
            let mut bought = mine.clone();
            bought[0].stats.bonus_attack_damage += 40.0;
            bought[0].stats.health += 300.0;
            let at = |team: &[Fighter], scale: f64| {
                simulate_with_steps(scene, team, &theirs, scale).map_or(f64::NAN, |o| o.margin)
            };
            let (coarse, fine) = (at(&mine, 1.0), at(&mine, 0.05));
            let (gained, truly) = (at(&bought, 1.0) - coarse, at(&bought, 0.05) - fine);
            margins.push((coarse - fine).abs());
            gains.push((gained - truly).abs());
            flipped += usize::from(gained * truly < 0.0 && truly.abs() > 0.2);
        }
        for (name, mut errors) in [("margin", margins), ("gain of a buy", gains)] {
            errors.sort_by(f64::total_cmp);
            println!(
                "{scene:?} {size}v{size} {name}: median {:.3} s, p90 {:.3}, p99 {:.3}, max {:.3}",
                quantile(&errors, 0.5),
                quantile(&errors, 0.9),
                quantile(&errors, 0.99),
                quantile(&errors, 1.0)
            );
        }
        println!("{scene:?} {size}v{size}: gain with the wrong sign in {flipped} of 400");
    }
}
