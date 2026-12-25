//! The minutes ahead a path is valued at, and what each one counts for.

use crate::economy::duration::ongoing_from;
use crate::lane::Lane;
use crate::stage::{scene_weights, Situation};

/// Minutes ahead at which the judge is asked; values between them are on a straight line.
pub(crate) const ANCHORS: usize = 4;
pub(crate) const AHEAD: [f64; ANCHORS] = [0.5, 6.0, 14.0, 26.0];
/// Nothing further ahead than this is looked at.
const HORIZON: usize = 30;
/// What is far ahead is less certain: its weight falls by a factor of e over this many minutes.
const DISCOUNT: f64 = 25.0;
/// Minutes counting for less than this share of the first are not worth a question.
const CUTOFF: f64 = 0.05;
/// A scene with less weight than this is not asked about.
const SCENE_CUTOFF: f64 = 0.03;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Point {
    pub minute: f64,
    /// Share of the whole value; all points add up to 1.
    pub weight: f64,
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

/// The scene weights with the negligible ones dropped and the rest adding up to 1.
pub(crate) fn trimmed(mut scenes: [f64; 3], cutoff: f64) -> [f64; 3] {
    for scene in &mut scenes {
        if *scene < cutoff {
            *scene = 0.0;
        }
    }
    let sum: f64 = scenes.iter().sum();
    scenes.map(|scene| scene / sum)
}

impl Clock {
    pub fn new(now: f64, lane: Lane, situation: &Situation) -> Clock {
        let mut points: Vec<Point> = Vec::new();
        for step in 0..HORIZON {
            let ahead = step as f64 + 0.5;
            let minute = now + ahead;
            let weight = ongoing_from(now, minute) * (-ahead / DISCOUNT).exp();
            if points
                .first()
                .is_some_and(|first| weight < CUTOFF * first.weight)
            {
                break;
            }
            let last = AHEAD.len() - 2;
            let anchor = AHEAD[1..].iter().position(|&a| ahead <= a).unwrap_or(last);
            let span = AHEAD[anchor + 1] - AHEAD[anchor];
            points.push(Point {
                minute,
                weight,
                scenes: trimmed(scene_weights(lane, now, situation, minute), SCENE_CUTOFF),
                anchor,
                blend: ((ahead - AHEAD[anchor]) / span).clamp(0.0, 1.0),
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
