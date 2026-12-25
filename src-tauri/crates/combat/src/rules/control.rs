//! Crowd control durations and slows.
//! <https://wiki.leagueoflegends.com/en-us/Tenacity>
//! <https://wiki.leagueoflegends.com/en-us/Slow_resist>

/// Tenacity does not take a control below this.
const SHORTEST: f64 = 0.3;

/// Seconds a control lasts on someone with `tenacity`. Airborne and suppression skip this.
pub fn shortened(seconds: f64, tenacity: f64) -> f64 {
    let floor = seconds.min(SHORTEST);
    (seconds * (1.0 - tenacity.min(1.0))).max(floor)
}

/// Slow resist multiplies the slow itself.
pub fn resisted_slow(share: f64, slow_resist: f64) -> f64 {
    share.clamp(0.0, 0.99) * (1.0 - slow_resist.clamp(0.0, 1.0))
}
