//! The simulator against real matches, next to two guesses that know nothing of fights. It is only
//! worth something if it beats both.

use advisor::Lane;
use combat::Tuning;
use serde::Serialize;

use super::row::{kinds, luck, mean, row, Row, Sample};
use super::shares::{even, Shares, MEASURES};
use super::Replay;
use crate::known::LANES;
use crate::parallel;
use crate::typical::lane_name;

/// Average shares of a group of players, by measure.
#[derive(Clone, Debug, Serialize)]
pub struct Group {
    pub name: String,
    pub players: usize,
    pub simulated: [Option<f64>; 3],
    pub real: [Option<f64>; 3],
}

#[derive(Clone, Debug, Serialize)]
pub struct Comparison {
    pub matches: usize,
    pub rows: Vec<Row>,
    pub lanes: Vec<Group>,
    /// In front and behind, by the range of the champion's attacks.
    pub profiles: Vec<Group>,
    /// Those whose damage is farthest from the real matches first.
    pub champions: Vec<Group>,
    /// Share of the damage teams took that no champion dealt.
    pub elsewhere: f64,
}

fn group(
    name: &str,
    replays: &[Replay],
    all: &[Shares],
    belongs: impl Fn(&Replay, usize) -> bool,
) -> Group {
    let seats: Vec<(usize, usize)> = (0..replays.len())
        .flat_map(|game| (0..10).map(move |seat| (game, seat)))
        .filter(|&(game, seat)| belongs(&replays[game], seat))
        .collect();
    let average = |of: &dyn Fn(usize) -> Shares| {
        std::array::from_fn(|measure: usize| {
            mean(
                seats
                    .iter()
                    .filter_map(|&(game, seat)| of(game)[measure][seat]),
            )
        })
    };
    Group {
        name: name.to_string(),
        players: seats.len(),
        simulated: average(&|game| all[game]),
        real: average(&|game| replays[game].real),
    }
}

/// How far a group's damage is off, dealt and taken. A champion dies too few times in a match for
/// its deaths to say anything about its sheet.
fn off(group: &Group) -> f64 {
    let pairs = group.simulated.iter().zip(&group.real).take(2);
    mean(pairs.filter_map(|(a, b)| Some((a.as_ref()? - b.as_ref()?).abs()))).unwrap_or(0.0)
}

pub fn compare(replays: &[Replay], tuning: &Tuning, threads: usize) -> Comparison {
    let all = parallel::map(threads, replays, |r| r.shares(tuning).unwrap_or_default());
    let mut rows = Vec::new();
    for (measure, name) in MEASURES.iter().enumerate() {
        let mut samples = Vec::new();
        for (game, (replay, shares)) in replays.iter().zip(&all).enumerate() {
            let pairs = shares[measure].iter().zip(&replay.real[measure]);
            samples.extend(pairs.enumerate().filter_map(|(seat, (simulated, real))| {
                Some(Sample {
                    game,
                    key: seat % 5,
                    simulated: (*simulated)?,
                    real: (*real)?,
                    even: even(measure),
                })
            }));
        }
        let luck = if measure == 2 { luck(replays) } else { None };
        rows.push(row(name, &samples, luck));
    }
    rows.extend(kinds(replays, threads));
    let lanes = LANES.iter().enumerate();
    let lane = |(at, lane): (usize, &Lane)| {
        group(lane_name(*lane), replays, &all, |_, seat| seat % 5 == at)
    };
    let mut names: Vec<&String> = replays.iter().flat_map(|r| &r.champions).collect();
    names.sort_unstable();
    names.dedup();
    let one = |name: &&String| group(name, replays, &all, |r, seat| r.champions[seat] == **name);
    let mut champions: Vec<Group> = names.iter().map(one).collect();
    champions.sort_by(|a, b| off(b).total_cmp(&off(a)));
    let elsewhere = replays.iter().flat_map(|r| r.elsewhere);
    Comparison {
        matches: replays.len(),
        rows,
        lanes: lanes.map(lane).collect(),
        profiles: vec![
            group("in front", replays, &all, |r, seat| r.front[seat]),
            group("behind", replays, &all, |r, seat| !r.front[seat]),
        ],
        champions,
        elsewhere: mean(elsewhere).unwrap_or(0.0),
    }
}
