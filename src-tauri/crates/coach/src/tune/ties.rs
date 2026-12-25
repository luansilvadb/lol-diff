//! How well the matches define each knob: the values that do as well as the best one, and how many
//! matches it would take to do better.

use super::bench::{apart, worse, Bench, Tried};

/// Values tried along the range of a knob.
const STEPS: usize = 8;
/// A knob counts as defined when values this far from the best one, in parts of its range, are
/// told apart from it.
const DEFINED: f64 = 0.25;
/// Standard errors a difference has to stand out by to be seen in four of five samples of matches
/// at the usual 5% of false alarms.
const SEEN: f64 = 2.8;

pub(super) struct Ties {
    /// The least and the largest place that tie with the best one, the other knobs held still.
    pub least: f64,
    pub most: f64,
    /// Matches it would take to define the knob; `None` when these see no difference at all.
    pub needed: Option<f64>,
}

/// Sets with `knob` at places all along its range, in order, and the others where they are.
pub(super) fn line(from: &[f64], knob: usize) -> Vec<Vec<f64>> {
    let mut places: Vec<f64> = (0..=STEPS).map(|step| step as f64 / STEPS as f64).collect();
    places.push(from[knob]);
    places.sort_by(f64::total_cmp);
    places.into_iter().map(|p| with(from, knob, p)).collect()
}

fn with(places: &[f64], knob: usize, place: f64) -> Vec<f64> {
    let mut places = places.to_vec();
    places[knob] = place;
    places
}

fn needed(best: &Tried, other: &Tried) -> Option<f64> {
    let (mean, deviation) = apart(&best.losses, &other.losses);
    (mean > 1e-9 && deviation.is_finite()).then(|| (SEEN * deviation / mean).powi(2).max(2.0))
}

pub(super) fn ties(bench: &Bench, found: &Tried, knob: usize) -> Ties {
    let line = bench.try_all(line(&found.places, knob));
    let places: Vec<f64> = line.iter().map(|tried| tried.places[knob]).collect();
    let by_cost = |a: &usize, b: &usize| bench.cost(&line[*a]).total_cmp(&bench.cost(&line[*b]));
    let best = (0..line.len()).min_by(by_cost).unwrap_or(0);
    let tied = |at: &usize| !worse(&line[best].losses, &line[*at].losses);
    let least = (0..best).rev().take_while(tied).last().unwrap_or(best);
    let most = (best..line.len()).take_while(tied).last().unwrap_or(best);
    let sides = [places[best] - DEFINED, places[best] + DEFINED];
    let sides = sides
        .into_iter()
        .filter(|place| (0.0..=1.0).contains(place));
    let sides = bench.try_all(sides.map(|p| with(&found.places, knob, p)).collect());
    let each: Option<Vec<f64>> = sides.iter().map(|s| needed(&line[best], s)).collect();
    Ties {
        least: places[least],
        most: places[most],
        needed: each.and_then(|all| all.into_iter().reduce(f64::max)),
    }
}
