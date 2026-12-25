//! The tables `advisor` turns into scene weights, worked out from the deaths counted: what
//! `advisor/src/stage/curves.rs` holds, so that nobody has to work them out by hand.

use serde::Serialize;

use super::{Told, SPAN};
use crate::known::LANES;

/// Five minutes a column; everything later is in the last one.
const COLUMNS: usize = 7;
/// Minutes a player's lane lasts: such fights go on at an even pace until about then.
const LANE_LASTS: f64 = 14.5;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Curves {
    /// Deaths of a player a minute, over the five lanes, by column.
    pub encounters: [f64; COLUMNS],
    pub team_fights: [f64; COLUMNS],
    /// How many times as many each lane has.
    pub encounters_by_lane: [f64; 5],
    pub team_fights_by_lane: [f64; 5],
    /// Deaths a minute in the lane, while there are lanes.
    pub lane: [f64; 5],
    /// People a side in team fights, by column.
    pub people: [f64; COLUMNS],
    /// Shares of the encounters of top and middle, and of the others: one against one, alone
    /// against more, more against one, and two against two.
    pub met: [[f64; 4]; 2],
}

fn column(row: &Told) -> usize {
    ((row.from / SPAN) as usize).min(COLUMNS - 1)
}

fn place(row: &Told) -> usize {
    let lanes = LANES.iter();
    let same = |&lane: &advisor::Lane| crate::typical::lane_name(lane) == row.lane;
    lanes
        .copied()
        .position(|lane| same(&lane))
        .unwrap_or_default()
}

/// The mean of a figure, each row counting for as much as `weight` says.
fn mean<'a>(rows: impl Iterator<Item = &'a Told>, of: impl Fn(&Told) -> Option<(f64, f64)>) -> f64 {
    let sum = rows
        .filter_map(of)
        .fold((0.0, 0.0), |sum, (value, weight)| {
            (sum.0 + value * weight, sum.1 + weight)
        });
    sum.0 / sum.1.max(1e-9)
}

/// `rows` as `by_kill` tells them.
pub fn curves(rows: &[Told]) -> Curves {
    let by_column = |of: &dyn Fn(&Told) -> Option<(f64, f64)>| -> [f64; COLUMNS] {
        std::array::from_fn(|at| mean(rows.iter().filter(|row| column(row) == at), of))
    };
    let deaths = |scene: usize| by_column(&|row| Some((row.deaths[scene], row.played)));
    let (encounters, team_fights) = (deaths(1), deaths(2));
    let of_lane = |at: usize| rows.iter().filter(move |row| place(row) == at);
    // What the lane has over what it would have, were it like the mean of all.
    let times = |scene: usize, usual: &[f64; COLUMNS]| -> [f64; 5] {
        std::array::from_fn(|at| {
            let real = mean(of_lane(at), |row| Some((row.deaths[scene], row.played)));
            real / mean(of_lane(at), |row| Some((usual[column(row)], row.played))).max(1e-9)
        })
    };
    Curves {
        encounters_by_lane: times(1, &encounters),
        team_fights_by_lane: times(2, &team_fights),
        encounters,
        team_fights,
        lane: std::array::from_fn(|at| {
            let all: f64 = of_lane(at).map(|row| row.deaths[0] * row.played).sum();
            // Every match is seen in its first minutes: those rows tell how many there were.
            let players = of_lane(at).map(|row| row.played).fold(0.0, f64::max) / SPAN;
            all / (players * LANE_LASTS).max(1e-9)
        }),
        people: by_column(&|row| Some((row.size?, row.fights[1]))),
        met: [[0, 2].as_slice(), &[1, 3, 4]].map(|places: &[usize]| {
            let there = || rows.iter().filter(|row| places.contains(&place(row)));
            std::array::from_fn(|kind| mean(there(), |row| Some((row.met?[kind], row.fights[0]))))
        }),
    }
}
