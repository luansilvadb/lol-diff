//! How many times one use of something lands on each enemy.

use super::aim::Aim;
use super::constants::MAX_SIDE;

/// One hit split over the enemies in `range` by attention, plus, for an area, hits on the others
/// standing by, `crowd` of each it could get.
pub(crate) fn spread(aim: &Aim, range: f64, area: f64, crowd: f64) -> [f64; MAX_SIDE] {
    let mut hits = aim.spread(range);
    let total: f64 = hits.iter().sum();
    if total <= 0.0 {
        return hits;
    }
    hits.iter_mut().for_each(|hit| *hit /= total);
    if area > 1.0 {
        let mut others = [0.0; MAX_SIDE];
        let mut available = 0.0;
        for (k, other) in others.iter_mut().enumerate().take(aim.count) {
            // What is in reach and not already taking the hit itself.
            let there = aim.reach(k, range) * (4.0 * aim.share[k]).min(1.0);
            *other = (there - hits[k]).max(0.0);
            available += *other;
        }
        if available > 0.0 {
            let extra = crowd * (area - 1.0).min(available) / available;
            for (hit, other) in hits.iter_mut().zip(others) {
                *hit += other * extra;
            }
        }
    }
    hits
}
