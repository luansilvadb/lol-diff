//! How long a shield stands, in the simulator's word for one.

/// All that is left of the simulator's shields stands until their time is over, as with nearly all
/// of the game's. One that decays takes in about as much as if it stood whole for half its time.
pub(crate) fn seconds(given: f64, decays: bool) -> f64 {
    if decays {
        0.5 * given
    } else {
        given
    }
}
