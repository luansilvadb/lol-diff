//! A cost that does not stay the same from one use to the next.

/// Each use made before the last one wore off leaves the next one dearer.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct Growth {
    /// What each use made multiplies `mana_cost` by, and what it adds to it.
    pub factor: f64,
    pub step: f64,
    /// Uses past which it grows no more.
    pub most: f64,
    /// Seconds without a use after which it is back to `mana_cost`.
    pub lasts: f64,
    /// Past the first, no use is made that would cost more than this; 0 for no limit.
    pub ceiling: f64,
}
