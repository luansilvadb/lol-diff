//! The time grid: fine while burst and first casts matter, and coarser little by little as the
//! fight settles and fewer of the fights are still going on. Steps that grow evenly are off by less
//! than as many in a few sizes, where each change of size is one more thing to be wrong about. It
//! never depends on the fighters, so it can never make the result jump.

use super::constants::HORIZON;

/// Steps to the end, and how many times longer the last is than the first.
const STEPS: f64 = 32.0;
const GROWN: f64 = 8.0;

/// `(time, step)` pairs. `scale` shrinks every step, which is how precision is measured.
pub(crate) fn steps(scale: f64) -> impl Iterator<Item = (f64, f64)> {
    let count = (STEPS / scale).round().max(1.0);
    let each = GROWN.powf(1.0 / (count - 1.0).max(1.0));
    let first = HORIZON * (each - 1.0) / (each.powf(count) - 1.0);
    let mut next = (0.0, first);
    (0..count as u32).map(move |_| {
        let now = next;
        next = (now.0 + now.1, now.1 * each);
        now
    })
}
