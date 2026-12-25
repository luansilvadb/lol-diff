use super::amount::Amount;
use crate::input::{AllyPick, ControlKind};

/// Damage by type, indexed by `DamageType as usize`.
pub(crate) type Damage = [Amount; 3];

/// An ability ready to run.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cast {
    /// Uses regained per second.
    pub recharge: f64,
    pub stored: f64,
    pub mana_cost: f64,
    pub cast_time: f64,
    /// Seconds one use takes to come out: the smoothing that keeps burst continuous.
    pub window: f64,
    /// Farthest a target can be, dash included.
    pub range: f64,
    pub dash: f64,
    /// Enemies hit at once.
    pub area: f64,
    pub damage: Damage,
    pub over_time: Damage,
    pub over_seconds: f64,
    pub on_attacks: Damage,
    pub attacks: f64,
    pub control: Option<(ControlKind, f64)>,
    pub slow: Option<(f64, f64)>,
    pub self_aid: Aid,
    pub ally_aid: Aid,
    pub pick: Option<AllyPick>,
    /// Whether the cast waits for an enemy in reach; otherwise it waits for an ally to hurt.
    pub offensive: bool,
}

/// A heal and a shield given by one cast.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Aid {
    pub heal: Amount,
    pub shield: Amount,
    pub shield_seconds: f64,
}

impl Aid {
    pub fn is_zero(&self) -> bool {
        self.heal.is_zero() && self.shield.is_zero()
    }
}
