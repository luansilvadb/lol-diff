//! The time grid: fine while burst and first casts matter, coarse once the fight is steady. It
//! never depends on the fighters, so it can never make the result jump.

use super::constants::HORIZON;

/// (end of the segment, step) in seconds.
const SEGMENTS: [(f64, f64); 3] = [(2.0, 0.25), (14.0, 0.5), (HORIZON, 1.0)];

/// `(time, step)` pairs. `scale` shrinks every step, which is how precision is measured.
pub(crate) fn steps(scale: f64) -> impl Iterator<Item = (f64, f64)> {
    let mut start = 0.0;
    SEGMENTS.into_iter().flat_map(move |(end, step)| {
        let from = start;
        start = end;
        let count = ((end - from) / (step * scale)).round().max(1.0);
        let dt = (end - from) / count;
        (0..count as u32).map(move |n| (from + f64::from(n) * dt, dt))
    })
}
