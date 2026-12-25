//! Armor and magic resistance.
//! <https://wiki.leagueoflegends.com/en-us/Armor>
//! <https://wiki.leagueoflegends.com/en-us/Armor_penetration>
//! <https://wiki.leagueoflegends.com/en-us/Magic_penetration>

/// Share of damage that gets through `resistance`.
#[inline]
pub fn multiplier(resistance: f64) -> f64 {
    if resistance >= 0.0 {
        100.0 / (100.0 + resistance)
    } else {
        2.0 - 100.0 / (100.0 - resistance)
    }
}

/// Resistance an attacker actually faces. The order is fixed by the game: flat reduction, percent
/// reduction, percent penetration, flat penetration (lethality counts 1:1 since V14.1). Only the
/// first step can push a resistance below zero; the others do nothing once it is not positive.
#[inline]
pub fn effective(
    resistance: f64,
    flat_reduction: f64,
    percent_reduction: f64,
    percent_penetration: f64,
    flat_penetration: f64,
) -> f64 {
    let reduced = resistance - flat_reduction;
    if reduced <= 0.0 {
        return reduced;
    }
    let pierced = reduced
        * (1.0 - percent_reduction.clamp(0.0, 1.0))
        * (1.0 - percent_penetration.clamp(0.0, 1.0));
    (pierced - flat_penetration.max(0.0)).max(0.0)
}
