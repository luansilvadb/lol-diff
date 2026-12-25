//! How the acceptance criteria are measured: many drawn fights in the three scenes.

use combat::{simulate_steady, simulate_with_steps, Fighter, Scene};

use super::margin;
use super::nudges::{Change, Purchase, NUDGES};
// Each test binary uses its own subset.
#[allow(unused_imports)]
pub use super::only::only;
use super::random::team;
use super::rng::Rng;

pub const SITUATIONS: [(Scene, usize); 4] = [
    (Scene::Lane, 1),
    (Scene::Encounter, 1),
    (Scene::Lane, 2),
    (Scene::TeamFight, 5),
];

pub type Match = (Vec<Fighter>, Vec<Fighter>);

pub fn matches(seed: u64, size: usize, count: usize) -> Vec<Match> {
    let mut rng = Rng::new(seed);
    (0..count)
        .map(|_| (team(&mut rng, size), team(&mut rng, size)))
        .collect()
}

pub type Margin = fn(Scene, &[Fighter], &[Fighter]) -> f64;

/// The margin of `simulate_steady`.
pub fn steady(scene: Scene, mine: &[Fighter], theirs: &[Fighter]) -> f64 {
    simulate_steady(scene, mine, theirs).map_or(f64::NAN, |o| o.margin)
}

/// How much each match's margin moves with `change` on my first fighter.
pub fn changes(scene: Scene, set: &[Match], change: Change) -> Vec<f64> {
    changes_by(margin, scene, set, change)
}

fn changes_by(measure: Margin, scene: Scene, set: &[Match], change: Change) -> Vec<f64> {
    set.iter()
        .map(|(mine, theirs)| {
            let mut bought = mine.clone();
            (change.1)(&mut bought[0].stats);
            measure(scene, &bought, theirs) - measure(scene, mine, theirs)
        })
        .collect()
}

/// Sorted sizes of the margin's moves under every 1% nudge.
pub fn nudged(scene: Scene, set: &[Match]) -> Vec<f64> {
    nudged_by(margin, scene, set)
}

pub fn nudged_by(measure: Margin, scene: Scene, set: &[Match]) -> Vec<f64> {
    let mut all: Vec<f64> = NUDGES
        .iter()
        .flat_map(|nudge| changes_by(measure, scene, set, *nudge))
        .map(f64::abs)
        .collect();
    all.sort_by(f64::total_cmp);
    all
}

/// Share of the sorted `values` above `limit`.
pub fn above(values: &[f64], limit: f64) -> f64 {
    values.iter().filter(|v| **v > limit).count() as f64 / values.len() as f64
}

pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    sorted[(q * (sorted.len() - 1) as f64) as usize]
}

/// How much the step length decides the gain of one purchase.
pub struct GridError {
    /// Sorted sizes of the gain's error against steps a fraction as long.
    pub errors: Vec<f64>,
    /// Gains worth telling apart (over 0.1 s), and how many of them come out with the wrong sign.
    pub counted: u32,
    pub flipped: u32,
}

impl GridError {
    /// Share of the gains worth telling apart whose sign comes out wrong.
    pub fn wrong(&self) -> f64 {
        f64::from(self.flipped) / f64::from(self.counted.max(1))
    }
}

/// The error of each purchase's gain against steps `fine` times as long.
pub fn grid_errors(scene: Scene, set: &[Match], fine: f64, items: &[Purchase]) -> Vec<GridError> {
    let at = |mine: &[Fighter], theirs: &[Fighter], scale: f64| {
        simulate_with_steps(scene, mine, theirs, scale).map_or(f64::NAN, |o| o.margin)
    };
    let mut found: Vec<(Vec<f64>, u32, u32)> = items.iter().map(|_| Default::default()).collect();
    for (mine, theirs) in set {
        let before = [at(mine, theirs, 1.0), at(mine, theirs, fine)];
        for ((_, buy), (errors, flipped, counted)) in items.iter().zip(&mut found) {
            let mut bought = mine.clone();
            buy(&mut bought[0]);
            let gain = at(&bought, theirs, 1.0) - before[0];
            let truly = at(&bought, theirs, fine) - before[1];
            errors.push((gain - truly).abs());
            if truly.abs() > 0.1 {
                *counted += 1;
                *flipped += u32::from(gain * truly < 0.0);
            }
        }
    }
    found
        .into_iter()
        .map(|(mut errors, flipped, counted)| {
            errors.sort_by(f64::total_cmp);
            GridError {
                errors,
                counted,
                flipped,
            }
        })
        .collect()
}
