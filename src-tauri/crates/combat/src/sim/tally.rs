use super::constants::MAX_UNITS;

/// Who did what during one step, by fighter.
#[derive(Clone, Copy)]
pub(crate) struct Tally {
    pub dealt: [f64; MAX_UNITS],
    pub taken: [f64; MAX_UNITS],
    pub prevented: [f64; MAX_UNITS],
    /// Life steal and omnivamp owed.
    pub leech: [f64; MAX_UNITS],
    /// Health after damage and healing, allowed below zero, to time a death between two steps.
    pub reached: [f64; MAX_UNITS],
}

impl Default for Tally {
    fn default() -> Self {
        Self {
            dealt: [0.0; MAX_UNITS],
            taken: [0.0; MAX_UNITS],
            prevented: [0.0; MAX_UNITS],
            leech: [0.0; MAX_UNITS],
            reached: [0.0; MAX_UNITS],
        }
    }
}
