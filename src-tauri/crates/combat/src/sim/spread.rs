//! How many times one use of something lands on each enemy.

use super::aim::Aim;
use super::constants::MAX_SIDE;
use super::smooth::Bounds;

/// One hit split over the enemies in `range` by attention, plus, for an area, hits on the others
/// standing by, `crowd` of each it could get.
pub(crate) fn spread(aim: &Aim, range: f64, area: f64, crowd: f64) -> [f64; MAX_SIDE] {
    let reach = aim.reaches(range);
    let mut hits = aim.among(range, &reach);
    let total: f64 = hits.iter().sum();
    // One part of less than this is no longer a number.
    if total < f64::MIN_POSITIVE {
        return hits;
    }
    let each = 1.0 / total;
    hits.iter_mut().for_each(|hit| *hit *= each);
    if area > 1.0 {
        let mut others = [0.0; MAX_SIDE];
        let mut available = 0.0;
        for (k, other) in others.iter_mut().enumerate().take(aim.count) {
            // What is in reach and not already taking the hit itself.
            let there = reach[k] * aim.present(k) * aim.caught[k];
            *other = (there - hits[k]).at_least(0.0);
            available += *other;
        }
        if available > 0.0 {
            let extra = crowd * (area - 1.0).at_most(available) / available;
            for (hit, other) in hits.iter_mut().zip(others) {
                *hit += other * extra;
            }
        }
    }
    hits
}
