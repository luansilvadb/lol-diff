//! The minutes a draft is fought at, and how often each kind of fight comes up around them.

use advisor::{encounters, scene_weights, Lane, Met, Situation};
use combat::Scene;

use super::shape::Shape;

/// Everyone is put on the field as they are at each of these.
pub(super) const MINUTES: [f64; 5] = [3.0, 6.0, 10.0, 16.0, 26.0];
/// Minutes each scene is fought at, by place in `MINUTES`: lanes while there are any, and the rest
/// once people leave them. By `Scene::index`.
pub(super) const FOUGHT_AT: [[usize; 3]; 3] = [[0, 1, 2], [2, 3, 4], [2, 3, 4]];

/// Share of 6,567 public ranked matches still going, every five minutes from the start.
const GOING: [f64; 11] = [1.0, 1.0, 1.0, 1.0, 1.0, 0.87, 0.50, 0.21, 0.08, 0.02, 0.01];
const STEP: f64 = 5.0;
/// Looks a minute.
const LOOKS: usize = 2;

fn going(minute: f64) -> f64 {
    let place = minute / STEP;
    let at = (place as usize).min(GOING.len() - 2);
    GOING[at] + (GOING[at + 1] - GOING[at]) * (place - at as f64).min(1.0)
}

/// How often someone of a lane is in each kind of fight.
pub(super) struct Often {
    /// By scene and place in `MINUTES`: fights for each minute of the match.
    fights: [[f64; MINUTES.len()]; 3],
    /// The kinds of encounter, whose shares add up to 1.
    met: Met,
}

impl Often {
    /// Every minute of a match counts for the share of matches that get to it, and its fights go to
    /// the minute fought at that is closest.
    pub fn of(lane: Lane, usual: &Situation) -> Often {
        let mut fights = [[0.0; MINUTES.len()]; 3];
        let mut lasts = 0.0;
        for look in 0..(GOING.len() - 1) * STEP as usize * LOOKS {
            let minute = (look as f64 + 0.5) / LOOKS as f64;
            let counts = going(minute);
            lasts += counts;
            let weights = scene_weights(lane, 0.0, usual, minute);
            for ((row, weight), places) in fights.iter_mut().zip(weights).zip(FOUGHT_AT) {
                let far = |at: &usize| (MINUTES[*at] - minute).abs();
                let closest = places.into_iter().min_by(|a, b| far(a).total_cmp(&far(b)));
                row[closest.unwrap_or_default()] += counts * weight;
            }
        }
        Often {
            fights: fights.map(|row| row.map(|sum| sum / lasts)),
            met: encounters(lane, 0.0, &[], 0.0),
        }
    }
    /// Fights of this shape for each minute of the match.
    pub fn fights(&self, shape: &Shape) -> f64 {
        let [lanes, met, teams] = &self.fights;
        match shape.scene {
            Scene::Lane => lanes[shape.minute],
            Scene::TeamFight => teams[shape.minute],
            Scene::Encounter => {
                let (kinds, alone) = match shape.finds {
                    false => (&self.met.found, shape.mine),
                    true => (&self.met.finds, shape.theirs),
                };
                // Alone against one, alone against two, two against two: from the side found.
                let kind = match (alone, shape.mine + shape.theirs) {
                    (_, 2) => 0,
                    (1, _) => 1,
                    _ => 2,
                };
                met[shape.minute] * kinds[kind]
            }
        }
    }
}
