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

/// Seconds that `times` applications of something that lasts `seconds`, spread over a step of `dt`,
/// keep it up for. Part of one adds part of its time and several are worth no more than the last;
/// but what is over before the step is starts again with each of them.
#[inline]
pub(crate) fn kept_up(seconds: f64, times: f64, dt: f64) -> f64 {
    (seconds * times).min(seconds.max(dt))
}

/// Seconds left on a status after them: a new application refreshes it rather than piling up.
#[inline]
pub(crate) fn refreshed(left: f64, seconds: f64, times: f64, dt: f64) -> f64 {
    (left + seconds * times).min(left.max(seconds).max(dt))
}

/// The shares left, at the end of a step of `dt`, of what was there from before and of what came
/// evenly during it, each lasting `seconds` on average: nobody remembers when each of them came.
/// What went meanwhile, times `seconds`, is how long all of them stood for.
#[inline]
pub(crate) fn outlasting(seconds: f64, dt: f64) -> (f64, f64) {
    let part = dt / seconds;
    let kept = (-part).exp();
    (kept, (1.0 - kept) / part)
}

/// Of what comes evenly over a step of `dt` and is paid evenly over `seconds` from there, the share
/// that is paid by its end, and the seconds that the rest takes.
#[inline]
pub(crate) fn paid(seconds: f64, dt: f64) -> (f64, f64) {
    if dt <= seconds {
        (0.5 * dt / seconds, seconds - 0.5 * dt)
    } else {
        // Only what came in the last `seconds` is not over yet.
        (1.0 - 0.5 * seconds / dt, 0.5 * seconds)
    }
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
