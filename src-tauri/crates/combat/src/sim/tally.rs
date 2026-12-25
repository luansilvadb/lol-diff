use super::constants::MAX_UNITS;

/// Who did what during one step, by fighter.
#[derive(Clone, Copy, Default)]
pub(crate) struct Tally {
    pub dealt: [f64; MAX_UNITS],
    pub taken: [f64; MAX_UNITS],
    pub prevented: [f64; MAX_UNITS],
    /// Life steal and omnivamp owed.
    pub leech: [f64; MAX_UNITS],
}
