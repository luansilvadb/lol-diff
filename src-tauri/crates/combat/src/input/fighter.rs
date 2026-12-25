use super::{Ability, Effect, Stats};

/// One participant of a fight.
#[derive(Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Fighter {
    pub stats: Stats,
    pub level: u8,
    /// `None` starts at full health.
    pub current_health: Option<f64>,
    /// `None` starts with full mana.
    pub current_mana: Option<f64>,
    pub abilities: Vec<Ability>,
    pub effects: Vec<Effect>,
}
