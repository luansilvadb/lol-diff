//! The few shapes that replace every "if above the line" of the model. Most of what they are asked
//! about is well to one side of its line, and there no division is needed: it is what a step spends
//! most of its time on.

/// 0 below `from`, 1 above `from + width`, linear between.
#[inline]
pub(crate) fn ramp(value: f64, from: f64, width: f64) -> f64 {
    let past = value - from;
    if past <= 0.0 {
        0.0
    } else if past >= width {
        1.0
    } else {
        past / width
    }
}

/// Share of a step of `dt` seconds covered by a status with `left` seconds to go.
#[inline]
pub(crate) fn covered(left: f64, dt: f64) -> f64 {
    ramp(left, 0.0, dt)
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

/// `max` and `min` for numbers known to be numbers. The standard ones put up with either not being
/// one, which takes five instructions where this takes one, and a step has hundreds of them. What
/// is no number still gives way to the bound, but not the other way round: where the bound itself may
/// not be one, `max` and `min` stay.
pub(crate) trait Bounds {
    fn at_least(self, floor: Self) -> Self;
    fn at_most(self, ceiling: Self) -> Self;
}

impl Bounds for f64 {
    #[inline(always)]
    fn at_least(self, floor: f64) -> f64 {
        if self > floor {
            self
        } else {
            floor
        }
    }

    #[inline(always)]
    fn at_most(self, ceiling: f64) -> f64 {
        if self < ceiling {
            self
        } else {
            ceiling
        }
    }
}
