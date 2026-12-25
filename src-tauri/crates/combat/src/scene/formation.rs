//! Where everyone stands when the scene begins. My side starts at negative positions.

use super::Scene;
use crate::sim::constants::MAX_UNITS;
use crate::sim::roster::Roster;
use crate::sim::run::Opening;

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
    let mut x = [0.0; MAX_UNITS];
    for (i, unit) in roster.units.iter().enumerate() {
        // Longer range stands further back, but by less than the range it gained.
        let behind = if roster.team(roster.side(i)).len() > 1 {
            ((unit.range - 125.0) * depth).clamp(0.0, 500.0 * depth)
        } else {
            0.0
        };
        let from_middle = 0.5 * gap + behind;
        x[i] = if roster.side(i) == 0 {
            -from_middle
        } else {
            from_middle
        };
    }
    Opening { x, delay }
}

/// The farthest any enemy can open from.
fn ambush_gap(roster: &Roster) -> f64 {
    roster
        .team(1)
        .map(|i| {
            let unit = &roster.units[i];
            unit.casts
                .iter()
                .filter(|cast| cast.offensive)
                .map(|cast| cast.range)
                .fold(unit.stats.attack_range, f64::max)
        })
        .fold(125.0, f64::max)
        .min(900.0)
}
