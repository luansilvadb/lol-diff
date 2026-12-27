//! The list made from what came of the fights.

use std::collections::BTreeMap;

use super::arena::{Tried, MOMENTS};
use super::field::MINUTES;
use super::fights::Measure;
use super::table::{lane_key, Force, OfLane, Own};
use crate::clashes::mean;
use crate::known::LANES;

/// What came of all the fights, by lane and champion.
pub struct Tally {
    pub(super) patch: String,
    pub(super) lanes: [Vec<(String, Vec<Tried>)>; 5],
}

fn rounded(figure: f64) -> f64 {
    // No minus zero in the file.
    (figure * 100.0).round() / 100.0 + 0.0
}

fn whole(tried: &Tried, measure: usize) -> f64 {
    tried.over.iter().map(|over| over[measure]).sum::<f64>() / MOMENTS as f64
}

/// Opponents this one, at `me`, does better against than the usual pick, and all it met. Itself is
/// none of them: no match has the same champion twice.
fn beaten(me: usize, all: &[Tried], measure: usize) -> (u32, u32) {
    let mut met: BTreeMap<usize, f64> = BTreeMap::new();
    for one in all.iter().filter(|one| one.against != me) {
        *met.entry(one.against).or_default() += whole(one, measure);
    }
    let beats = met.values().filter(|&&sum| sum > 0.0).count();
    (beats as u32, met.len() as u32)
}

fn own(at: usize, all: &[Tried], measure: usize) -> Own {
    let told = |figure: &dyn Fn(&Tried) -> f64| {
        let score = mean(all.iter().map(|one| (one.game, figure(one))));
        [score.mean, score.doubt].map(rounded)
    };
    let [mean, margin] = told(&|one| whole(one, measure));
    let moments = (0..MOMENTS).map(|moment| told(&|one| one.over[moment][measure]));
    let (beats, faced) = beaten(at, all, measure);
    Own {
        mean,
        margin,
        moments: moments.collect(),
        beats,
        faced,
        fights: all.iter().map(|one| one.fights).sum(),
    }
}

impl Tally {
    /// The list by this measure, no lane of it proven yet.
    pub fn told(&self, measure: Measure) -> Force {
        let lanes = LANES.iter().zip(&self.lanes).map(|(&lane, all)| {
            let champions = all.iter().enumerate();
            let champions = champions
                .map(|(at, (champion, all))| (champion.clone(), own(at, all, measure as usize)));
            let of = OfLane {
                proven: false,
                champions: champions.collect(),
            };
            (lane_key(lane).to_string(), of)
        });
        let lanes: BTreeMap<String, OfLane> = lanes.collect();
        let all = lanes.values().flat_map(|lane| lane.champions.values());
        Force {
            patch: self.patch.clone(),
            fights: all.map(|own| u64::from(own.fights)).sum(),
            minutes: MINUTES.map(|minute| minute as u32).to_vec(),
            lanes,
        }
    }
}
