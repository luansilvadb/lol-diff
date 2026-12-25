//! What a second is worth in gold: the one figure that ties the thresholds of this crate to the
//! scale of the judge. When the judge changes its scale, this changes and nothing else does.

/// Seconds a minute that a piece of gold brings when it is well spent: over the champions of
/// `coach worth crates/coach/first-look.txt`, the median of the stat that gives each one most is
/// 1.6 for 1000 gold.
pub(crate) const SECONDS_PER_GOLD: f64 = 0.0016;

/// Seconds a minute that this much gold brings once it is spent, or that a thing is worth which the
/// shop sells for it.
pub const fn worth_of(gold: f64) -> f64 {
    gold * SECONDS_PER_GOLD
}
