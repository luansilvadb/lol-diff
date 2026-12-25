//! The few shapes that replace every "if above the line" of the model.

/// 0 below `from`, 1 above `from + width`, linear between.
#[inline]
pub(crate) fn ramp(value: f64, from: f64, width: f64) -> f64 {
    ((value - from) / width).clamp(0.0, 1.0)
}

/// Mean of `clamp(x / width, 0, 1)` while `x` goes linearly from `a` to `b`. Exact, so the moment
/// of a death falls between two steps instead of on the grid.
#[inline]
pub(crate) fn mean_ramp(a: f64, b: f64, width: f64) -> f64 {
    let (a, b) = (a / width, b / width);
    let area = |x: f64| {
        if x <= 0.0 {
            0.0
        } else if x < 1.0 {
            0.5 * x * x
        } else {
            x - 0.5
        }
    };
    if (a - b).abs() < 1e-9 {
        a.clamp(0.0, 1.0)
    } else {
        ((area(a) - area(b)) / (a - b)).clamp(0.0, 1.0)
    }
}

/// Share of a step of `dt` seconds covered by a status with `left` seconds to go.
#[inline]
pub(crate) fn covered(left: f64, dt: f64) -> f64 {
    (left / dt).clamp(0.0, 1.0)
}
