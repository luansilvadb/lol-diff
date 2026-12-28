//! A count that builds during the fight and gives stats as it does.

use super::offense::Gains;

#[derive(Clone, Debug, Default)]
pub(crate) struct Stack {
    /// The effect in `Fighter::effects` that declared it.
    pub source: u8,
    pub per_attack: f64,
    pub per_hit: f64,
    pub per_cast: f64,
    pub abilities: u16,
    pub per_second: f64,
    pub max: f64,
    /// 0 for those that never go.
    pub seconds: f64,
    pub each: Gains,
    pub at_max: Gains,
    /// The first attack's own: the second one neither builds it nor has what it gives.
    pub of_first: bool,
}
