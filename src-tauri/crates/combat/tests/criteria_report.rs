//! The acceptance criteria, measured and printed; speed is in `speed.rs`. Run in release:
//! `cargo test --release -p combat --test criteria_report -- --ignored --nocapture`

mod common;

use std::thread;

use combat::{DamageType, Scene};
use common::criteria::{
    above, changes, grid_errors, matches, nudged_by, only, quantile, steady, GridError, Margin,
    Match, SITUATIONS,
};
use common::margin;
use common::nudges::{Change, Purchase, ARMOR, ITEMS, MAGIC_RESIST, PURCHASES};

/// Runs every job on its own thread and prints what each one tells in the order given.
fn told<J: Send>(jobs: Vec<J>, tell: impl Fn(J) -> Vec<String> + Sync) {
    let tell = &tell;
    thread::scope(|scope| {
        let running: Vec<_> = jobs
            .into_iter()
            .map(|job| scope.spawn(move || tell(job)))
            .collect();
        for job in running {
            for line in job.join().unwrap_or_default() {
                println!("{line}");
            }
        }
    });
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn continuity() {
    let engines: [(&str, Margin); 2] = [("simulate", margin), ("simulate_steady", steady)];
    let mut jobs = Vec::new();
    for engine in engines {
        for seed in [31, 77, 1234] {
            jobs.extend(SITUATIONS.map(|situation| (engine, seed, situation)));
        }
    }
    told(jobs, |((engine, measure), seed, (scene, size))| {
        let found = nudged_by(measure, scene, &matches(seed, size, 600));
        vec![format!(
            "{engine} seed {seed} {scene:?} {size}v{size}: 1% nudges p99.9 {:.3} s, over 0.15: {:.3}%, over 0.5: {:.3}%, max {:.2}",
            quantile(&found, 0.999),
            100.0 * above(&found, 0.15),
            100.0 * above(&found, 0.5),
            quantile(&found, 1.0)
        )]
    });
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn grid() {
    told(SITUATIONS.to_vec(), |(scene, size)| {
        let found = grid_errors(scene, &matches(33, size, 400), 0.05, &ITEMS);
        let line = |((name, _), gain): (&Purchase, GridError)| {
            format!(
                "{scene:?} {size}v{size} {name}: error of a gain p90 {:.3} s, p99 {:.3}, wrong sign {:.2}% ({} of {})",
                quantile(&gain.errors, 0.9),
                quantile(&gain.errors, 0.99),
                100.0 * gain.wrong(),
                gain.flipped,
                gain.counted
            )
        };
        ITEMS.iter().zip(found).map(line).collect()
    });
}

fn harm(scene: Scene, size: usize, set: &[Match], change: Change) -> String {
    let found = changes(scene, set, change);
    let hurt = found.iter().filter(|c| **c < -0.1).count() as f64 / found.len() as f64;
    let worst = found.iter().copied().fold(0.0, f64::min);
    let mean = found.iter().sum::<f64>() / found.len() as f64;
    format!(
        "{scene:?} {size}v{size} {}: hurts over 0.1 s in {:.2}%, worst {worst:.2}, mean {mean:+.3}",
        change.0,
        100.0 * hurt
    )
}

#[test]
#[ignore = "a measurement, not a check: run it in release"]
fn monotonicity() {
    told(SITUATIONS.to_vec(), |(scene, size)| {
        let set = matches(32, size, 600);
        let mut lines = Vec::new();
        for (change, kind) in [
            (ARMOR, DamageType::Physical),
            (MAGIC_RESIST, DamageType::Magic),
        ] {
            let mut against = set.clone();
            against.iter_mut().for_each(|m| only(&mut m.1, kind));
            lines.push(harm(scene, size, &against, change));
        }
        lines.extend(PURCHASES.map(|change| harm(scene, size, &set, change)));
        lines
    });
}
