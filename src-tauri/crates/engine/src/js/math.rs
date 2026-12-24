//! Truthiness, `Math.round`, `Math.max`, `Math.min` and numeric sorting.

use std::cmp::Ordering;

/// `!!x`: 0, -0 and NaN are false.
pub fn truthy(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}

/// `x || 0`.
pub fn or_zero(x: f64) -> f64 {
    if truthy(x) {
        x
    } else {
        0.0
    }
}

/// `Math.round`: halves go up, and what rounds to zero from below stays negative.
pub fn round(x: f64) -> f64 {
    let floor = x.floor();
    let rounded = if x - floor >= 0.5 { floor + 1.0 } else { floor };
    if rounded == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        rounded
    }
}

/// `Math.max`: NaN when either is NaN, and +0 above -0.
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b || (a == b && a.is_sign_positive()) {
        a
    } else {
        b
    }
}

/// `Math.min`: NaN when either is NaN, and -0 below +0.
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b || (a == b && a.is_sign_negative()) {
        a
    } else {
        b
    }
}

/// The order of `sort((a, b) => b - a)`. NaN keys, which the callers never produce, go last
/// instead of upsetting the sort.
pub fn descending(a: f64, b: f64) -> Ordering {
    b.partial_cmp(&a).unwrap_or_else(|| a.is_nan().cmp(&b.is_nan()))
}
