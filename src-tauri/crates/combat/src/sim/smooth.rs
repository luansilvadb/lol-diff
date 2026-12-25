//! The few shapes that replace every "if above the line" of the model.

/// 0 below `from`, 1 above `from + width`, linear between.
#[inline]
pub(crate) fn ramp(value: f64, from: f64, width: f64) -> f64 {
    ((value - from) / width).clamp(0.0, 1.0)
}

/// Share of a step of `dt` seconds covered by a status with `left` seconds to go.
#[inline]
pub(crate) fn covered(left: f64, dt: f64) -> f64 {
    (left / dt).clamp(0.0, 1.0)
}

/// Seconds left on a status after `seconds` more of it land `times` times: a new application
/// refreshes it rather than piling up, and part of an application adds part of its time.
#[inline]
pub(crate) fn refreshed(left: f64, seconds: f64, times: f64) -> f64 {
    (left + seconds * times.min(1.0)).min(left.max(seconds))
}

/// How many times a cycle of `every` events has completed after `count` events, smoothed: exact at
/// whole multiples and rising evenly between them.
#[inline]
pub(crate) fn completed(count: f64, every: f64) -> f64 {
    (count - (every - 1.0)).clamp(0.0, 1.0) + (count - every).max(0.0) / every
}
