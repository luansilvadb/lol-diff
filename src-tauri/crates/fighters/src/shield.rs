//! How long a shield stands, in the simulator's word for one.

use combat::PacketEffect;

/// The simulator's shields fade evenly until their time ends, and nearly all of the game's stand
/// whole until then. One that fades takes in as much over twice the time.
pub(crate) fn standing(seconds: f64) -> f64 {
    2.0 * seconds
}

/// The seconds of a shield of the game, which is told apart when it decays.
pub(crate) fn seconds(given: f64, decays: bool) -> f64 {
    if decays {
        given
    } else {
        standing(given)
    }
}

/// A shield that stands whole for `seconds`.
pub(crate) fn whole(seconds: f64, magic_only: bool) -> PacketEffect {
    PacketEffect::Shield { seconds: standing(seconds), magic_only }
}
