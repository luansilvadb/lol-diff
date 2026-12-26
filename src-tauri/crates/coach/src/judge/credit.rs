//! What the plain numbers of my items count for.

use combat::{Fighter, Stats};

/// Part of the health, armor and magic resist of my items that is counted. In a fight a point of
/// them does what the simulator says; in a match the seconds gained by them win a little less than
/// those gained by damage or by an effect. Told by who won 13,143 public matches (`coach matches`),
/// with the rest of the fight equal: 0.77 ±0.37 of as much, and 0.65 ±0.52 with a later simulator.
/// The README says what else was tried, and how sure this is. One number for every champion and
/// every item.
const RAW_DEFENSE: f64 = 0.75;

/// `full` with as much of what its items add to being hard to kill as counts. `bare` is the same
/// fighter without items.
pub(crate) fn credited(mut full: Fighter, bare: &Stats) -> Fighter {
    let counts = |full: &mut f64, bare: f64| *full = bare + RAW_DEFENSE * (*full - bare);
    counts(&mut full.stats.health, bare.health);
    counts(&mut full.stats.armor, bare.armor);
    counts(&mut full.stats.magic_resist, bare.magic_resist);
    full
}
