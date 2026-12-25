//! The search for the knobs, on the real simulator.

mod common;

use coach::facts::{even_errors, Replay};
use coach::tune::{model, tune, tuning, Effort, Range};
use combat::Tuning;
use common::matches::{drawn, ended, ready, THREADS};
use common::{world, Draw};

/// How far from the real matches each end of a knob is, against where it is now.
fn pull(replays: &[Replay], knob: usize, range: &Range) -> f64 {
    let even = even_errors(replays);
    let start: Vec<f64> = model().iter().map(|r| r.start).collect();
    let at = |value: f64| {
        let mut values = start.clone();
        values[knob] = value;
        let loss = |r: &Replay| r.loss(&r.shares(&tuning(&values)).unwrap_or_default(), &even);
        replays.iter().map(loss).sum::<f64>()
    };
    at(range.least).max(at(range.most)) - at(range.start)
}

/// With the real simulator: matches are made with its two strongest knobs moved, and the search
/// has to find where to. Whatever the knobs are called today.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "minutes without optimisation: run it in release"
)]
fn it_finds_the_knobs_of_the_real_simulator() {
    let Some(world) = world() else { return };
    let mut draw = Draw::new(2025);
    let played = drawn(world, &mut draw, 8);
    let plain = ended(world, &played, &Tuning::default(), &mut draw);
    let plain = ready(world, &plain);
    let ranges = model();
    let mut strongest: Vec<usize> = (0..ranges.len()).collect();
    strongest.sort_by(|&a, &b| pull(&plain, b, &ranges[b]).total_cmp(&pull(&plain, a, &ranges[a])));
    strongest.truncate(2);
    let mut truth: Vec<f64> = ranges.iter().map(|range| range.start).collect();
    for &knob in &strongest {
        let range = &ranges[knob];
        let middle = (range.least + range.most) / 2.0;
        let way = if range.start < middle { 0.4 } else { -0.4 };
        truth[knob] += way * (range.most - range.least);
    }
    let real = ended(world, &played, &tuning(&truth), &mut draw);
    let real = ready(world, &real);
    let even = even_errors(&real);
    let loss = |game: usize, values: &[f64]| {
        let shares = real[game].shares(&tuning(values)).unwrap_or_default();
        real[game].loss(&shares, &even)
    };
    let effort = Effort {
        folds: 2,
        population: 12,
        parents: 4,
        rounds: 6,
        threads: 2 * THREADS,
        ..Effort::default()
    };
    let found = tune(&ranges, real.len(), &loss, &effort);
    assert!(found.stands, "{found:?}");
    for knob in strongest {
        let range = &ranges[knob];
        let off = (found.values[knob] - truth[knob]).abs() / (range.most - range.least);
        assert!(off < 0.1, "{} is {off:.2} off: {found:?}", range.name);
    }
}
