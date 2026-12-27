//! What a champion has at a level.

use crate::js::max;

/// A champion stat at a level (Riot's growth curve).
pub fn stat_at(base: f64, per_level: f64, level: f64) -> f64 {
    let n = max(1.0, level) - 1.0;
    base + per_level * n * (0.7025 + 0.0175 * n)
}
