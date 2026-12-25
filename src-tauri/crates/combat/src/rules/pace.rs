//! How often things happen.

/// <https://wiki.leagueoflegends.com/en-us/Haste>: capped at 500.
pub const MAX_HASTE: f64 = 500.0;
/// <https://wiki.leagueoflegends.com/en-us/Attack_speed>
pub const MAX_ATTACK_SPEED: f64 = 3.003;

/// Cooldown left after ability haste: `base * 100 / (100 + haste)`.
pub fn cooldown(base: f64, haste: f64) -> f64 {
    base * 100.0 / (100.0 + haste.clamp(0.0, MAX_HASTE))
}

/// Attacks per second once `bonus` (a share) multiplies the champion's ratio, under the cap.
#[inline]
pub fn attack_speed(total: f64, ratio: f64, bonus: f64) -> f64 {
    (total + ratio * bonus).clamp(0.0, MAX_ATTACK_SPEED)
}
