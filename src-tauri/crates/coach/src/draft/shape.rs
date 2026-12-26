//! The fights a pair of picks is told apart by: who is there besides them, and who finds whom.

use advisor::people;
use combat::{simulate, Fighter, Scene};

use super::clock::{FOUGHT_AT, MINUTES};

/// A kind of fight, seen from one side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shape {
    pub scene: Scene,
    /// Place in `MINUTES`.
    pub minute: usize,
    /// People on this side and on the other.
    pub mine: usize,
    pub theirs: usize,
    /// This side is the one that finds the other.
    pub finds: bool,
}

/// Everybody on a team, and everybody on it but me.
const TEAM: f64 = 5.0;
const ALLIES: f64 = 4.0;
/// Encounters: people on each side, and whether this one finds the other.
const ENCOUNTERS: [(usize, usize, bool); 6] = [
    (1, 1, false),
    (1, 2, false),
    (2, 2, false),
    (1, 1, true),
    (2, 1, true),
    (2, 2, true),
];

impl Shape {
    /// The same fight as the other side sees it.
    pub fn mirrored(self) -> Shape {
        Shape {
            mine: self.theirs,
            theirs: self.mine,
            finds: self.scene == Scene::Encounter && !self.finds,
            ..self
        }
    }

    /// How likely an enemy, or an ally, is to be in one of these. Who shares a lane is in all of
    /// its fights.
    pub fn there(&self, ally: bool) -> f64 {
        match (self.scene, ally) {
            (Scene::Lane, _) => 1.0,
            (_, true) => self.mine.saturating_sub(1) as f64 / ALLIES,
            (_, false) => self.theirs as f64 / TEAM,
        }
    }

    /// How much more the fight costs the other side, in seconds. One the simulator refuses is a
    /// fault of a sheet, and tells nothing.
    pub fn margin(&self, mine: &[Fighter], theirs: &[Fighter]) -> f64 {
        // For `combat` the second side is always the one that finds the first.
        let fought = match self.finds {
            true => simulate(self.scene, theirs, mine).map(|outcome| -outcome.margin),
            false => simulate(self.scene, mine, theirs).map(|outcome| outcome.margin),
        };
        let told = fought.ok().filter(|margin| margin.is_finite());
        told.unwrap_or(0.0)
    }
}

/// Every kind of fight. `in_lane` people to a side in a lane, where the two share one.
pub(super) fn shapes(in_lane: Option<usize>) -> Vec<Shape> {
    let mut out = Vec::new();
    let [lanes, met, teams] = FOUGHT_AT;
    let even = |scene, minute, many| Shape {
        scene,
        minute,
        mine: many,
        theirs: many,
        finds: false,
    };
    if let Some(many) = in_lane {
        out.extend(lanes.map(|minute| even(Scene::Lane, minute, many)));
    }
    for minute in met {
        out.extend(ENCOUNTERS.map(|(mine, theirs, finds)| Shape {
            scene: Scene::Encounter,
            minute,
            mine,
            theirs,
            finds,
        }));
    }
    for minute in teams {
        // Three or four to a side, whichever is closer to the real ones of the minute.
        let many = people(MINUTES[minute]).round() as usize;
        out.push(even(Scene::TeamFight, minute, many));
    }
    out
}
