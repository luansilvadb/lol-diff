//! The search: sets of knobs are drawn, the best ones are kept, crossed and shaken a little, less
//! and less every round.

use super::bench::{worse, worse_by, Bench, Tried};
use super::ties::line;
use super::Effort;
use crate::draw::Draw;

/// How far a knob is shaken, in parts of its range: in the first round and in the last.
const SHAKE: (f64, f64) = (0.25, 0.02);

/// The first and the last step of the walk to the exact place, in parts of a knob's range.
const STEPS: (f64, f64) = (0.125, 0.01);
/// Standard errors the best of dozens of values has to win by: among so many, one always looks good.
const PICKED: f64 = 3.0;

/// The best set found from `from` on. Never worse than `from`.
fn evolve(bench: &Bench, effort: &Effort, from: Tried) -> Tried {
    let draw = &mut Draw::new(effort.seed);
    let shaken = |places: &[f64], by: f64, draw: &mut Draw| {
        let mut places = places.to_vec();
        for place in &mut places {
            // Half of them: a set that is good but for one knob has to be able to move it alone.
            if draw.unit() < 0.5 {
                *place = (*place + by * draw.bell()).clamp(0.0, 1.0);
            }
        }
        places
    };
    let first = (1..effort.population).map(|at| {
        if at % 2 == 0 {
            return shaken(&from.places, SHAKE.0, draw);
        }
        from.places.iter().map(|_| draw.unit()).collect()
    });
    let first = first.collect();
    let mut kept = bench.try_all(first);
    kept.push(from);
    let keep_best = |all: &mut Vec<Tried>| {
        // A stable sort, so that equals stay in the order they were drawn in.
        all.sort_by(|a, b| bench.cost(a).total_cmp(&bench.cost(b)));
        all.truncate(effort.parents.max(1));
    };
    keep_best(&mut kept);
    for round in 1..effort.rounds {
        let done = round as f64 / effort.rounds as f64;
        let by = SHAKE.0 * (SHAKE.1 / SHAKE.0).powf(done);
        let child = |_| {
            let (one, other) = (draw.below(kept.len()), draw.below(kept.len()));
            let pairs = kept[one].places.iter().zip(&kept[other].places);
            let crossed: Vec<f64> = pairs
                .map(|(a, b)| if draw.unit() < 0.5 { *a } else { *b })
                .collect();
            shaken(&crossed, by, draw)
        };
        let children = (0..effort.population).map(child).collect();
        kept.extend(bench.try_all(children));
        keep_best(&mut kept);
    }
    kept.swap_remove(0)
}

/// Puts back, one at a time, every knob that the matches do not clearly want moved.
fn put_back(bench: &Bench, mut now: Tried) -> Tried {
    let start = bench.start();
    loop {
        let moved = (0..start.len()).filter(|&knob| now.places[knob] != start[knob]);
        let without = moved.map(|knob| {
            let mut places = now.places.clone();
            places[knob] = start[knob];
            places
        });
        let without = bench.try_all(without.collect());
        let mut idle: Vec<Tried> = without
            .into_iter()
            .filter(|other| !worse(&now.losses, &other.losses))
            .collect();
        idle.sort_by(|a, b| bench.cost(a).total_cmp(&bench.cost(b)));
        match idle.into_iter().next() {
            Some(other) => now = other,
            None => return now,
        }
    }
}

/// Moves the one knob that wins most by itself, if any clearly does. What was put back beside
/// others may be worth moving now that they are gone.
fn move_one(bench: &Bench, now: &Tried) -> Option<Tried> {
    let lines = (0..now.places.len()).flat_map(|knob| line(&now.places, knob));
    let better = bench.try_all(lines.collect()).into_iter();
    let better = better.filter(|other| worse_by(PICKED, &other.losses, &now.losses));
    better.min_by(|a, b| bench.cost(a).total_cmp(&bench.cost(b)))
}

/// Walks the knobs that were moved to the best place around, in ever shorter steps: rounds of
/// drawing find which way to go, and seldom how far.
fn polish(bench: &Bench, mut now: Tried) -> Tried {
    let start = bench.start();
    let mut step = STEPS.0;
    while step > STEPS.1 {
        let moved = (0..start.len()).filter(|&knob| now.places[knob] != start[knob]);
        let beside = moved.flat_map(|knob| [(knob, -step), (knob, step)]);
        let beside = beside.map(|(knob, by)| {
            let mut places = now.places.clone();
            places[knob] = (places[knob] + by).clamp(0.0, 1.0);
            places
        });
        let beside = bench.try_all(beside.collect()).into_iter();
        let best = beside.min_by(|a, b| bench.cost(a).total_cmp(&bench.cost(b)));
        match best.filter(|best| bench.cost(best) < bench.cost(&now)) {
            Some(best) => now = best,
            None => step /= 2.0,
        }
    }
    now
}

/// The whole search: evolve, put back what is not needed, find the exact place of what is left,
/// and see that no knob alone does more.
pub(super) fn search(bench: &Bench, effort: &Effort) -> Tried {
    let start = bench.start();
    let Some(from) = bench.try_all(vec![start.clone()]).pop() else {
        return Tried {
            places: start,
            losses: Vec::new(),
        };
    };
    let mut found = polish(bench, put_back(bench, evolve(bench, effort, from)));
    for _ in 0..start.len() {
        match move_one(bench, &found) {
            Some(better) => found = polish(bench, better),
            None => break,
        }
    }
    found
}
