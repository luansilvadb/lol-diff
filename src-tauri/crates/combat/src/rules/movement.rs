//! Movement speed. <https://wiki.leagueoflegends.com/en-us/Movement_speed>

/// Soft caps on the raw speed (bonuses and the strongest slow already applied).
#[inline]
pub fn soft_capped(raw: f64) -> f64 {
    if raw > 490.0 {
        raw * 0.5 + 230.0
    } else if raw > 415.0 {
        raw * 0.8 + 83.0
    } else if raw >= 220.0 {
        raw
    } else if raw >= 0.0 {
        110.0 + raw * 0.5
    } else {
        110.0 + raw * 0.01
    }
}
