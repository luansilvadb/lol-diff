//! Kills one after the other put together into the fights they were part of.

use advisor::{Lane, Scene};

use super::super::record::{Kill, Near};
use super::Seats;

/// Kills this close together, in minutes, with somebody in common are one fight.
const APART: f64 = 20.0 / 60.0;
/// In matches told kill by kill, those who share a lane meet there at an even pace until about
/// this minute; the few times they do later are encounters like any other.
const LANES_LAST: f64 = 15.0;

#[derive(Clone, Debug, Default)]
pub(super) struct Fight {
    pub last: f64,
    /// Everybody credited with something, or dead.
    pub people: Vec<usize>,
    /// The most seen on each side.
    pub sizes: [usize; 2],
    /// Minute and victim of each kill.
    pub deaths: Vec<(f64, usize)>,
}

/// Kills nobody made (towers, monsters) are part of no fight.
pub(super) fn fights(kills: &[Kill], seats: &Seats) -> Vec<Fight> {
    let known = |kill: &&Kill| kill.minute.is_finite() && kill.victim < seats.side.len();
    let mut kills: Vec<&Kill> = kills.iter().filter(known).collect();
    kills.sort_by(|a, b| a.minute.total_cmp(&b.minute));
    let mut out: Vec<Fight> = Vec::new();
    for kill in kills {
        let Some(killer) = kill.killer.filter(|&at| at < seats.side.len()) else {
            continue;
        };
        let helpers = kill
            .assists
            .iter()
            .copied()
            .filter(|&at| at < seats.side.len());
        let there: Vec<usize> = [killer, kill.victim].into_iter().chain(helpers).collect();
        let goes_on = |fight: &Fight| {
            kill.minute - fight.last <= APART && there.iter().any(|who| fight.people.contains(who))
        };
        let at = out.iter().rposition(goes_on).unwrap_or_else(|| {
            out.push(Fight::default());
            out.len() - 1
        });
        out[at].take(kill, killer, there, seats);
    }
    out
}

impl Fight {
    fn take(&mut self, kill: &Kill, killer: usize, there: Vec<usize>, seats: &Seats) {
        for who in there {
            if !self.people.contains(&who) {
                self.people.push(who);
            }
        }
        self.last = kill.minute;
        self.deaths.push((kill.minute, kill.victim));
        let near = |near: &Option<Near>| 1 + near.as_ref().map_or(0, Near::count);
        let stood = [
            (killer, &kill.near_killer),
            (kill.victim, &kill.near_victim),
        ];
        for (who, others) in stood {
            let side = seats.side[who];
            let credited = self
                .people
                .iter()
                .filter(|&&at| seats.side[at] == side)
                .count();
            let seen = credited.max(near(others)).min(5);
            self.sizes[side] = self.sizes[side].max(seen);
        }
    }

    /// People on a side, the two sides averaged.
    pub fn size(&self) -> f64 {
        (self.sizes[0] + self.sizes[1]) as f64 / 2.0
    }

    /// A lane fight is between those who share the lane, while there are lanes. Somebody found
    /// alone is an encounter, however many came.
    pub fn scene(&self, lanes: &[Lane; 10]) -> Scene {
        let [one, other] = self.sizes;
        if one.min(other) > 1 && one.max(other) > 2 {
            return Scene::Teamfight;
        }
        let bottom = |lane: Lane| match lane {
            Lane::Support => Lane::Bottom,
            other => other,
        };
        let mut all = self.people.iter().map(|&at| bottom(lanes[at]));
        let first = all.next().unwrap_or(Lane::Jungle);
        let shared = first != Lane::Jungle && all.all(|lane| lane == first);
        if shared && self.last <= LANES_LAST {
            Scene::Lane
        } else {
            Scene::Encounter
        }
    }
}
