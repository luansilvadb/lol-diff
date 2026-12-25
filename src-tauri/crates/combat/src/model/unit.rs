use super::amount::Amount;
use super::cast::Cast;
use super::perks::Perks;
use crate::input::Stats;

/// A fighter as the simulation reads it. Built once, so that no step allocates.
#[derive(Clone, Debug)]
pub(crate) struct Unit {
    /// Sanitized attributes, allies' auras included.
    pub stats: Stats,
    pub start_health: f64,
    pub start_mana: f64,
    /// Distance the fighter tries to hold from whom it hits.
    pub range: f64,
    /// Rough damage per second by type: what makes someone worth focusing.
    pub threat: [f64; 3],
    /// The basic attack before critical strikes.
    pub attack: Amount,
    /// Extra share of damage granted by allies.
    pub damage_share: f64,
    pub casts: Vec<Cast>,
    pub perks: Perks,
}
