//! The lasting effects that keep a fighter up.

use super::amount::Amount;
use super::cast::Hit;

#[derive(Clone, Debug)]
pub(crate) struct Defense {
    /// Shares of damage that still get through: 1.0 means no reduction.
    pub take_all: f64,
    pub take_attacks: f64,
    pub take_crit: f64,
    pub cuts: Vec<(u8, f64)>,
    pub lifelines: Vec<Lifeline>,
    pub barriers: Vec<(u8, Amount, bool)>,
    pub spell_shields: f64,
    pub spell_shield_source: u8,
    /// Source, share of health and seconds.
    pub stasis: Vec<(u8, f64, f64)>,
    pub undying: f64,
    pub undying_source: u8,
    /// Source, share of health brought back and the delay.
    pub revive: Option<(u8, f64, f64)>,
    pub reflect: Vec<(u8, Hit)>,
    pub reflect_anti_heal: f64,
}

/// A shield and a heal that come in as health reaches a share.
#[derive(Clone, Debug)]
pub(crate) struct Lifeline {
    pub source: u8,
    pub below: f64,
    pub shield: Amount,
    pub heal: Amount,
    pub seconds: f64,
    pub magic_only: bool,
}

impl Default for Defense {
    fn default() -> Self {
        Self {
            take_all: 1.0,
            take_attacks: 1.0,
            take_crit: 1.0,
            cuts: Vec::new(),
            lifelines: Vec::new(),
            barriers: Vec::new(),
            spell_shields: 0.0,
            spell_shield_source: 0,
            stasis: Vec::new(),
            undying: 0.0,
            undying_source: 0,
            revive: None,
            reflect: Vec::new(),
            reflect_anti_heal: 0.0,
        }
    }
}
