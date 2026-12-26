//! Figures between the points they were counted at.

/// The value at `at` on the straight lines through the points; past the last one, the last line goes
/// on. No points at all are worth 0.
pub(crate) fn along(points: &[f64], values: &[f64], at: f64) -> f64 {
    let known = points.iter().zip(values);
    let mut out = values.first().copied().unwrap_or(0.0);
    for ((from, low), (to, high)) in known.clone().zip(known.skip(1)) {
        out = low + (high - low) * (at - from) / (to - from);
        if *to >= at {
            break;
        }
    }
    out
}
