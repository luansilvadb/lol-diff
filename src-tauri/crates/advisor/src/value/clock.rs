//! The minutes ahead a path is valued at, and what each one counts for.

use crate::economy::duration::ongoing_from;
use crate::lane::Lane;
use crate::stage::{scene_weights, Situation};

/// Minutes ahead at which the judge is asked; values between them are on a straight line.
pub(crate) const ANCHORS: usize = 4;
const AHEAD: [f64; ANCHORS] = [0.5, 6.0, 14.0, 26.0];
/// Nothing further ahead than this is looked at.
pub(super) const HORIZON: usize = 30;
/// What is far ahead is less certain: its weight falls by a factor of e over this many minutes.
const DISCOUNT: f64 = 25.0;
/// Minutes counting for less than this share of the first are not worth a question.
pub(super) const CUTOFF: f64 = 0.05;
/// A scene with less than this share of the minute is not asked about.
pub(super) const SCENE_CUTOFF: f64 = 0.03;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Point {
    pub minute: f64,
    /// Share of the whole value; all points add up to 1.
    pub weight: f64,
    /// Fights of each kind in this minute.
    pub scenes: [f64; 3],
    /// The anchor at or before the minute, and how far the minute is towards the next one.
    pub anchor: usize,
    pub blend: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct Clock {
    pub points: Vec<Point>,
    /// The anchors as minutes of the match.
    pub anchors: [f64; ANCHORS],
}

/// The scene weights without those under `cutoff` of them all, whose share goes to the others.
pub(crate) fn trimmed(scenes: [f64; 3], cutoff: f64) -> [f64; 3] {
    let all: f64 = scenes.iter().sum();
    let kept = scenes.map(|scene| if scene < cutoff * all { 0.0 } else { scene });
    let left: f64 = kept.iter().sum();
    kept.map(|scene| scene * all / left.max(f64::MIN_POSITIVE))
}

/// What a minute `ahead` of now counts for: the chance that the match gets there, less for what is
/// far ahead.
pub(super) fn weight(now: f64, ahead: f64) -> f64 {
    ongoing_from(now, now + ahead) * (-ahead / DISCOUNT).exp()
}

/// The anchor before a minute this far ahead, and how far it is towards the next one.
fn between(ahead: f64) -> (usize, f64) {
    let mut pairs = AHEAD.iter().zip(AHEAD.iter().skip(1)).enumerate();
    let found = pairs.clone().find(|(_, (_, &to))| ahead <= to);
    let found = found.or_else(|| pairs.next_back());
    found.map_or((0, 0.0), |(at, (from, to))| {
        (at, ((ahead - from) / (to - from)).clamp(0.0, 1.0))
    })
}

impl Clock {
    pub fn new(now: f64, lane: Lane, situation: &Situation) -> Clock {
        let mut points: Vec<Point> = Vec::new();
        for step in 0..HORIZON {
            let ahead = step as f64 + 0.5;
            let minute = now + ahead;
            let weight = weight(now, ahead);
            if points
                .first()
                .is_some_and(|first| weight < CUTOFF * first.weight)
            {
                break;
            }
            let (anchor, blend) = between(ahead);
            points.push(Point {
                minute,
                weight,
                scenes: trimmed(scene_weights(lane, now, situation, minute), SCENE_CUTOFF),
                anchor,
                blend,
            });
        }
        let total: f64 = points.iter().map(|p| p.weight).sum();
        for point in &mut points {
            point.weight /= total;
        }
        Clock {
            points,
            anchors: AHEAD.map(|ahead| now + ahead),
        }
    }
}
