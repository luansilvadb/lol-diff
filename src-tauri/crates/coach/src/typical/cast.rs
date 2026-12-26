//! The few champions that stand for everyone who plays a lane: those that leave every champion
//! of the lane as close as possible to one of them, each champion counting for how often it is
//! played. The lane is what is measured (`traits`); nobody picks a name.

use super::traits::{deviation, Traits, TRAITS};
use super::Extra;
use crate::lineup::LINEUPS;

/// Percent of the lane's games from which a champion belongs to it.
pub(super) const SEEN: f64 = 0.5;

pub(super) struct Player<'a> {
    pub champion: &'a str,
    pub rate: f64,
    pub traits: Traits,
}

/// Distances with every trait on one scale.
fn distances(players: &[Player]) -> Vec<Vec<f64>> {
    let scales: [f64; TRAITS] = std::array::from_fn(|t| {
        let all = players.iter().filter_map(|p| p.traits.get(t).copied());
        let all: Vec<f64> = all.collect();
        deviation(&all).max(1e-9)
    });
    let between = |a: &Player, b: &Player| -> f64 {
        let both = a.traits.iter().zip(&b.traits).zip(&scales);
        let steps = both.map(|((a, b), scale)| (a - b) / scale);
        steps.map(|step| step * step).sum::<f64>().sqrt()
    };
    let row = |a: &Player| players.iter().map(|b| between(a, b)).collect();
    players.iter().map(row).collect()
}

/// How far everyone is from the closest of `chosen`.
fn cost(players: &[Player], distances: &[Vec<f64>], chosen: &[usize]) -> f64 {
    let closest = |row: &Vec<f64>| {
        let all = chosen.iter().filter_map(|&c| row.get(c).copied());
        all.fold(f64::INFINITY, f64::min)
    };
    let all = players.iter().zip(distances);
    all.map(|(player, row)| player.rate * closest(row)).sum()
}

/// Adds the best one at a time, then trades any of them for a better one while there is one.
pub(super) fn cast(players: &[Player]) -> Vec<Extra> {
    let distances = distances(players);
    let price = |chosen: &[usize]| cost(players, &distances, chosen);
    let mut chosen: Vec<usize> = Vec::new();
    while chosen.len() < LINEUPS.min(players.len()) {
        let left = (0..players.len()).filter(|at| !chosen.contains(at));
        let with = left.map(|at| (price(&[chosen.as_slice(), &[at]].concat()), at));
        match with.min_by(|a, b| a.0.total_cmp(&b.0)) {
            Some((_, at)) => chosen.push(at),
            None => break,
        }
    }
    let mut best = price(&chosen);
    loop {
        let mut better = None;
        for place in 0..chosen.len() {
            for at in (0..players.len()).filter(|at| !chosen.contains(at)) {
                let mut other = chosen.clone();
                if let Some(old) = other.get_mut(place) {
                    *old = at;
                }
                let cost = price(&other);
                if cost < best - 1e-9 {
                    (best, better) = (cost, Some(other));
                }
            }
        }
        match better {
            Some(other) => chosen = other,
            None => break,
        }
    }
    shares(players, &distances, &chosen)
}

fn shares(players: &[Player], distances: &[Vec<f64>], chosen: &[usize]) -> Vec<Extra> {
    let mut sums = vec![0.0; chosen.len()];
    for (player, row) in players.iter().zip(distances) {
        let far = |one: &usize| row.get(*one).copied().unwrap_or(f64::INFINITY);
        let near = chosen.iter().zip(&mut sums);
        if let Some((_, sum)) = near.min_by(|a, b| far(a.0).total_cmp(&far(b.0))) {
            *sum += player.rate;
        }
    }
    let total: f64 = sums.iter().sum::<f64>().max(1e-9);
    let all = chosen.iter().zip(sums);
    let all = all.filter_map(|(&at, sum)| Some((players.get(at)?, sum)));
    all.map(|(player, sum)| Extra {
        champion: player.champion.to_string(),
        share: sum / total,
    })
    .collect()
}
