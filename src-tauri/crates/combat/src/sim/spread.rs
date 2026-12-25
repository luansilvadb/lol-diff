//! How many times one use of something lands on each enemy.

use super::constants::MAX_SIDE;
use super::foes::Foes;

/// One hit split over the enemies in `range`, plus, for an area, a hit on others standing by.
pub(crate) fn spread(foes: &Foes, range: f64, area: f64) -> [f64; MAX_SIDE] {
    let mut hits = [0.0; MAX_SIDE];
    let (mut total, mut targets) = (0.0, 0.0);
    for (k, hit) in hits.iter_mut().enumerate().take(foes.count) {
        let reach = foes.reach(k, range);
        *hit = foes.share[k] * reach;
        total += *hit;
        targets += foes.open[k] * reach;
    }
    if total <= 0.0 {
        return hits;
    }
    // As in the choice of targets: a sliver of an opening draws only a sliver of the hit.
    let presence = f64::min(targets, 1.0);
    hits.iter_mut().for_each(|hit| *hit *= presence / total);
    if area > 1.0 {
        let mut others = [0.0; MAX_SIDE];
        let mut available = 0.0;
        for (k, other) in others.iter_mut().enumerate().take(foes.count) {
            // What is in reach and not already taking the hit itself.
            *other = (foes.reach(k, range) * foes.open[k] - hits[k]).max(0.0);
            available += *other;
        }
        if available > 0.0 {
            let extra = (area - 1.0).min(available) / available;
            for (hit, other) in hits.iter_mut().zip(others) {
                *hit += other * extra;
            }
        }
    }
    hits
}
