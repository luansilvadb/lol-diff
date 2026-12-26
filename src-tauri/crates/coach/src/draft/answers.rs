//! What an enemy who picks later may answer with.

/// The enemies who answer a pick choose among those that hurt it most: this share of the games of
/// their lane.
const WORST: f64 = 0.2;

/// Mean of the worst share of what may happen, each with its likelihood.
pub(super) fn worst(mut all: Vec<(f64, f64)>) -> f64 {
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let whole = WORST * all.iter().map(|(_, share)| share).sum::<f64>();
    let mut left = whole;
    let mut sum = 0.0;
    for (seconds, share) in all {
        let part = share.min(left);
        sum += part * seconds;
        left -= part;
    }
    sum / whole.max(f64::MIN_POSITIVE)
}
