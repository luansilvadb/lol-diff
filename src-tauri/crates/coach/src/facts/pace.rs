//! How much happens each minute, simulated and real. How often people fight is counted, not
//! simulated: this says whether the count and the fights agree, and how deadly each kind of fight
//! is here, which `advisor` needs to turn deaths counted into fights.

use combat::Tuning;
use serde::Serialize;

use super::deeds::tuned;
use super::Replay;
use crate::known::LANES;
use crate::parallel;
use crate::typical::lane_name;

/// Deaths and damage to champions a minute of a lane.
#[derive(Clone, Debug, Default, Serialize)]
pub struct LanePace {
    pub lane: String,
    /// Simulated, then real.
    pub deaths: [f64; 2],
    pub damage: [f64; 2],
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Pace {
    /// Chance of dying in one lane trade, encounter and team fight: `DEADLY` in `advisor`.
    pub deadly: [f64; 3],
    pub lanes: Vec<LanePace>,
}

pub fn pace(replays: &[Replay], tuning: &Tuning, threads: usize) -> Pace {
    let all = parallel::map(threads, replays, |replay| replay.fight(&tuned(tuning)));
    let (mut died, mut fights) = ([0.0; 3], [0.0; 3]);
    let mut lanes: Vec<LanePace> = LANES
        .iter()
        .map(|&lane| LanePace {
            lane: lane_name(lane).to_string(),
            ..LanePace::default()
        })
        .collect();
    let players = 2.0 * replays.len().max(1) as f64;
    for (replay, fought) in replays.iter().zip(all) {
        let Some((deeds, scenes)) = fought else {
            continue;
        };
        for (scene, (done, times)) in scenes.iter().enumerate() {
            died[scene] += done.deaths;
            fights[scene] += times;
        }
        for (seat, real) in replay.each_minute.iter().enumerate() {
            let (done, lane) = (&deeds[seat / 5][seat % 5], &mut lanes[seat % 5]);
            lane.deaths[0] += done.deaths / players;
            lane.damage[0] += done.dealt / players;
            lane.deaths[1] += real[0] / players;
            lane.damage[1] += real[1] / players;
        }
    }
    Pace {
        deadly: std::array::from_fn(|scene| died[scene] / fights[scene].max(1e-9)),
        lanes,
    }
}
