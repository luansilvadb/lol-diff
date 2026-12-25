//! How far apart everyone is when the scene begins.

use super::Scene;
use crate::sim::board::Opening;
use crate::sim::constants::MAX_SIDE;
use crate::sim::roster::Roster;

/// Gap between the two front lines.
const LANE_GAP: f64 = 700.0;
const TEAM_GAP: f64 = 900.0;
/// Seconds my player takes to answer an enemy that found them.
const SURPRISE: f64 = 0.5;

pub(crate) fn opening(scene: Scene, roster: &Roster) -> Opening {
    let (gap, depth, delay) = match scene {
        Scene::Lane => (LANE_GAP, 0.3, [0.0; 2]),
        Scene::TeamFight => (TEAM_GAP, 0.6, [0.0; 2]),
        // Whoever finds my player starts where it can already hit.
        Scene::Encounter => (ambush_gap(roster), 0.0, [SURPRISE, 0.0]),
    };
    // Longer range stands further back, but by less than the range it gained.
    let behind = |i: usize| {
        if roster.team(roster.side(i)).len() > 1 {
            let range = roster.units[i].stats.attack_range;
            ((range - 125.0) * depth).clamp(0.0, 500.0 * depth)
        } else {
            0.0
        }
    };
    let mut distance = [[0.0; MAX_SIDE]; MAX_SIDE];
    for (a, i) in roster.team(0).enumerate() {
        for (b, j) in roster.team(1).enumerate() {
            distance[a][b] = gap + behind(i) + behind(j);
        }
    }
    Opening { distance, delay }
}

/// The farthest any enemy can open from.
fn ambush_gap(roster: &Roster) -> f64 {
    let farthest = roster.team(1).map(|i| roster.units[i].reach);
    farthest.fold(125.0, f64::max).min(900.0)
}
