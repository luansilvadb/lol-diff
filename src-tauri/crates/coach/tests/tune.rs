//! The search for the simulator's knobs, on made-up matches whose answer is known. No sheet and no
//! fight is needed: what is tested is whether it finds what is there and leaves alone what is not.

mod common;

use coach::tune::{tune, Effort, Range, Tuned};
use common::Draw;

const PLAYERS: usize = 10;
const MATCHES: usize = 24;
/// Knobs of the made-up model: the last one does nothing.
const KNOBS: usize = 4;

fn unit(draw: &mut Draw) -> f64 {
    draw.below(10_001) as f64 / 10_000.0
}

fn ranges() -> Vec<Range> {
    let range = |(name, least, most, start): (&str, f64, f64, f64)| Range {
        name: name.to_string(),
        least,
        most,
        start,
    };
    let all = [
        ("one", 0.0, 1.0, 0.5),
        ("two", 10.0, 30.0, 15.0),
        ("three", -1.0, 1.0, 0.0),
        ("idle", 0.0, 5.0, 2.0),
    ];
    all.into_iter().map(range).collect()
}

/// What each player is like: how much each knob matters to them.
type Likes = Vec<[f64; KNOBS]>;

fn matches(draw: &mut Draw) -> Vec<Likes> {
    let player = |draw: &mut Draw| {
        let mut likes = [0.0; KNOBS];
        likes[..KNOBS - 1].fill_with(|| 2.0 * unit(draw) - 1.0);
        likes
    };
    let one = |draw: &mut Draw| (0..PLAYERS).map(|_| player(draw)).collect();
    (0..MATCHES).map(|_| one(draw)).collect()
}

/// Everyone's share of the match with these values. A knob moves shares from some players to
/// others and never makes them more alike: whatever does wins a little on any facts, even on noise.
fn shares(likes: &Likes, values: &[f64]) -> Vec<f64> {
    let ranges = ranges();
    let weight = |likes: &[f64; KNOBS]| {
        let knobs = likes.iter().zip(values).zip(&ranges);
        let turned = knobs.filter(|((like, _), _)| **like != 0.0);
        let turned = turned.map(|((like, v), r)| {
            let place = (v - r.least) / (r.most - r.least);
            ((like + place) * std::f64::consts::PI).sin()
        });
        turned.sum::<f64>().exp()
    };
    let all: Vec<f64> = likes.iter().map(weight).collect();
    let total: f64 = all.iter().sum();
    all.iter().map(|one| one / total).collect()
}

fn effort(threads: usize) -> Effort {
    Effort {
        threads,
        ..Effort::default()
    }
}

/// Searches for the knobs behind `real`, one list of shares for each match.
fn search(all: &[Likes], real: &[Vec<f64>], threads: usize) -> Tuned {
    let loss = |game: usize, values: &[f64]| {
        let guess = shares(&all[game], values);
        let apart = guess.iter().zip(&real[game]).map(|(a, b)| (a - b).abs());
        apart.sum::<f64>()
    };
    tune(&ranges(), all.len(), &loss, &effort(threads))
}

/// Shares of players nobody's knobs explain.
fn noise(draw: &mut Draw) -> Vec<Vec<f64>> {
    let one = |draw: &mut Draw| {
        let all: Vec<f64> = (0..PLAYERS).map(|_| unit(draw) + 0.1).collect();
        let total: f64 = all.iter().sum();
        all.iter().map(|one| one / total).collect()
    };
    (0..MATCHES).map(|_| one(draw)).collect()
}

#[test]
fn it_finds_the_knobs_a_blurred_set_of_matches_was_made_with() {
    let mut draw = Draw::new(3);
    let all = matches(&mut draw);
    let truth = [0.8, 24.0, -0.6, 2.0];
    let mut blurred = |likes: &Likes| -> Vec<f64> {
        let exact = shares(likes, &truth).into_iter();
        exact.map(|s| s * (0.8 + 0.4 * unit(&mut draw))).collect()
    };
    let real: Vec<Vec<f64>> = all.iter().map(&mut blurred).collect();
    let found = search(&all, &real, 4);
    assert!(found.stands, "{found:?}");
    assert!(found.hidden.after < 0.5 * found.hidden.before, "{found:?}");
    for (at, knob) in found.knobs.iter().enumerate() {
        let width = knob.range.most - knob.range.least;
        let off = (found.values[at] - truth[at]).abs() / width;
        assert!(off < 0.08, "{} is {off:.2} off", knob.range.name);
    }
    let idle = &found.knobs[KNOBS - 1];
    assert_eq!(idle.needed, None);
    assert_eq!(idle.ties, (idle.range.least, idle.range.most));
    assert!(found.knobs[0].needed.is_some_and(|n| n < MATCHES as f64));
}

#[test]
fn it_stays_where_it_is_when_the_matches_say_nothing() {
    const TIMES: u64 = 40;
    let mut moved = 0;
    for seed in 0..TIMES {
        let mut draw = Draw::new(100 + seed);
        let all = matches(&mut draw);
        let real = noise(&mut draw);
        let found = search(&all, &real, 4);
        let start: Vec<f64> = ranges().iter().map(|range| range.start).collect();
        moved += u64::from(found.values != start);
    }
    // Two standard errors let chance through now and then: about one time in thirty.
    assert!(moved * 10 <= TIMES, "moved {moved} times of {TIMES}");
}

#[test]
fn the_same_seed_finds_the_same_on_any_number_of_threads() {
    let mut draw = Draw::new(8);
    let all = matches(&mut draw);
    let real: Vec<Vec<f64>> = all
        .iter()
        .map(|m| shares(m, &[0.7, 20.0, 0.3, 1.0]))
        .collect();
    assert_eq!(search(&all, &real, 1), search(&all, &real, 5));
}
