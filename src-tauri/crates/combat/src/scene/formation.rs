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
/// Share of their health people start a fight in a lane with, for coming out of the last one: the
/// mean of 90 decoded matches. After the lanes it is 0.95 or more, as good as all of it.
const WORN: f64 = 0.85;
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
    let half = half * staying(roster.units.len());
    Opening {
        distance: [[gap; MAX_SIDE]; MAX_SIDE],
        delay,
        half,
        rhythm,
    }
}

/// How the time each one spends fighting falls with the people in the fight. In 90 decoded matches,
/// the share of the seconds of a fight in which someone hurts anybody was 0.72 with 2 people in it,
/// 0.50 with 3 or 4, 0.36 with 5 or 6 and 0.27 with 7 or more: they come one after the other, leave,
/// and wait out of reach for an opening. What each one takes out of the others is the same in all.
const APART: f64 = 0.7;

/// Seconds that go by for each one that somebody spends fighting. The fight is run over the seconds
/// fought; cooldowns and regeneration go on during the others.
pub(crate) fn stretch(people: usize) -> f64 {
    (0.5 * people as f64).powf(APART).max(1.0)
}

/// How much longer each one goes on fighting with all ten there than with two. In the same matches a
/// person fought for 4.7 s with 2 people in the fight, 5 with 3 or 4, 5.1 with 5 or 6 and over 6.2
/// with 7 or more: a skirmish ends about as soon as a duel, and only what most of both teams came to
/// is seen through.
const SEEN_THROUGH: f64 = 0.6;

fn staying(people: usize) -> f64 {
    let past_two = (people as f64 - 2.0).max(0.0) / 8.0;
    1.0 + SEEN_THROUGH * past_two * past_two
}

/// What someone who leaves a fight of the scene with nothing left costs, in deaths.
pub(crate) fn close_call(scene: Scene, tuning: &Tuning) -> f64 {
    match scene {
        Scene::Lane => tuning.lane_close_call,
        Scene::Encounter | Scene::TeamFight => tuning.close_call,
    }
}

/// How long before a fight of the scene the last one was.
pub(crate) fn rhythm(scene: Scene, tuning: &Tuning) -> Rhythm {
    let between = tuning.between_fights;
    match scene {
        Scene::Lane => Rhythm::mixed(TRADES, TRADE_GAP * between, PICKED_GAP * between).worn(WORN),
        Scene::Encounter | Scene::TeamFight => Rhythm::every(between),
    }
}

/// The farthest any enemy can open from.
fn ambush_gap(roster: &Roster) -> f64 {
    let farthest = roster.team(1).map(|i| roster.units[i].reach);
    farthest.fold(125.0, f64::max).min(900.0)
}
