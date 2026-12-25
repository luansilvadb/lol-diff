//! How far apart everyone is when the scene begins.

use super::Scene;
use crate::sim::board::Opening;
use crate::sim::constants::MAX_SIDE;
use crate::sim::rhythm::Rhythm;
use crate::sim::roster::Roster;
use crate::tuning::Tuning;

/// Gap between the two teams.
const LANE_GAP: f64 = 700.0;
const TEAM_GAP: f64 = 900.0;
/// Seconds my player takes to answer an enemy that found them.
const SURPRISE: f64 = 0.5;

/// Half of what goes on in a lane is trades, which come several times as often as fights and which
/// nobody waits for a long cooldown to make. The other half are the fights for real, and those are
/// picked: people wait for what they need, up to twice the usual time.
const TRADES: f64 = 0.5;
const TRADE_GAP: f64 = 1.0 / 3.0;
const PICKED_GAP: f64 = 2.0;

pub(crate) fn opening(scene: Scene, roster: &Roster, rhythm: Rhythm) -> Opening {
    // Everyone arrives together: who stands in front and who behind comes out of how close each one
    // wants to be, as they walk.
    let (gap, delay) = match scene {
        Scene::Lane => (LANE_GAP, [0.0; 2]),
        Scene::TeamFight => (TEAM_GAP, [0.0; 2]),
        // Whoever finds my player starts where it can already hit.
        Scene::Encounter => (ambush_gap(roster), [SURPRISE, 0.0]),
    };
    let half = match scene {
        Scene::Lane => roster.tuning.trade_seconds,
        Scene::Encounter | Scene::TeamFight => roster.tuning.fight_seconds,
    };
    Opening {
        distance: [[gap; MAX_SIDE]; MAX_SIDE],
        delay,
        half,
        rhythm,
    }
}

/// How long before a fight of the scene the last one was.
pub(crate) fn rhythm(scene: Scene, tuning: &Tuning) -> Rhythm {
    let between = tuning.between_fights;
    match scene {
        Scene::Lane => Rhythm::mixed(TRADES, TRADE_GAP * between, PICKED_GAP * between),
        Scene::Encounter | Scene::TeamFight => Rhythm::every(between),
    }
}

/// The farthest any enemy can open from.
fn ambush_gap(roster: &Roster) -> f64 {
    let farthest = roster.team(1).map(|i| roster.units[i].reach);
    farthest.fold(125.0, f64::max).min(900.0)
}
