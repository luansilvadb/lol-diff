//! Healing and shields.
//! <https://wiki.leagueoflegends.com/en-us/Grievous_Wounds>: 40% less healing and regeneration,
//! shields untouched.
//! <https://wiki.leagueoflegends.com/en-us/Heal_and_shield_power>: raises the heals and shields a
//! fighter casts, not life steal, omnivamp or regeneration.

pub const GRIEVOUS_WOUNDS: f64 = 0.4;

/// Multiplier of the heals a fighter receives when Grievous Wounds covers `covered` of the step.
#[inline]
pub fn wounded(covered: f64) -> f64 {
    1.0 - GRIEVOUS_WOUNDS * covered.clamp(0.0, 1.0)
}
