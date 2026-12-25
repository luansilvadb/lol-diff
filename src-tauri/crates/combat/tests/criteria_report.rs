//! The acceptance criteria, measured and printed; speed is in `speed.rs`. Run in release:
//! `cargo test --release -p combat --test criteria_report -- --ignored --nocapture`

mod common;

use combat::{DamageType, Scene};
use common::criteria::{
    above, changes, grid_error, matches, nudged, only, quantile, Match, SITUATIONS,
};
use common::nudges::{Change, ARMOR, MAGIC_RESIST, PURCHASES};

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn continuity() {
    for (scene, size) in SITUATIONS {
        let found = nudged(scene, &matches(31, size, 600));
        println!(
            "{scene:?} {size}v{size}: 1% nudges p99.9 {:.3} s, over 0.15: {:.3}%, over 0.5: {:.3}%, max {:.2}",
            quantile(&found, 0.999),
            100.0 * above(&found, 0.15),
            100.0 * above(&found, 0.5),
            quantile(&found, 1.0)
        );
    }
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn grid() {
    for (scene, size) in SITUATIONS {
        let (errors, wrong) = grid_error(scene, &matches(33, size, 400), 0.05);
        println!(
            "{scene:?} {size}v{size}: error of a gain p90 {:.3} s, p99 {:.3}, wrong sign {:.2}%",
            quantile(&errors, 0.9),
            quantile(&errors, 0.99),
            100.0 * wrong
        );
    }
}

fn harm(scene: Scene, size: usize, set: &[Match], change: Change) {
    let found = changes(scene, set, change);
    let hurt = found.iter().filter(|c| **c < -0.1).count() as f64 / found.len() as f64;
    let worst = found.iter().copied().fold(0.0, f64::min);
    let mean = found.iter().sum::<f64>() / found.len() as f64;
    println!(
        "{scene:?} {size}v{size} {}: hurts over 0.1 s in {:.2}%, worst {worst:.2}, mean {mean:+.3}",
        change.0,
        100.0 * hurt
    );
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn monotonicity() {
    for (scene, size) in SITUATIONS {
        let set = matches(32, size, 600);
        for (change, kind) in [
            (ARMOR, DamageType::Physical),
            (MAGIC_RESIST, DamageType::Magic),
        ] {
            let mut against = set.clone();
            against.iter_mut().for_each(|m| only(&mut m.1, kind));
            harm(scene, size, &against, change);
        }
        for change in PURCHASES {
            harm(scene, size, &set, change);
        }
    }
}
