//! The lasting effects that keep a fighter up.

use super::amount::Amount;
use super::payload::Hit;
use crate::input::AllyPick;

#[derive(Clone, Debug)]
pub(crate) struct Defense {
    /// Shares of damage that still get through: 1.0 means no reduction.
    pub take_all: f64,
    pub take_attacks: f64,
    pub take_crit: f64,
    pub cuts: Vec<(u8, f64)>,
    pub lifelines: Vec<Lifeline>,
    pub barriers: Vec<(u8, Amount, bool)>,
    /// How much of the shield against an ability comes back each second; 0 without one.
    pub spell_shield: f64,
    pub stasis: Vec<Stasis>,
    /// Seconds it cannot die for, and how much of that comes back each second.
    pub undying: (f64, f64),
    pub revives: Vec<Revive>,
    pub reflect: Vec<(u8, Hit)>,
    pub reflect_anti_heal: f64,
    /// Shares of damage of each type that still get through, and of abilities' damage.
    pub take_kind: [f64; 3],
    pub take_abilities: f64,
    /// Flat damage off each basic attack taken, and the most of it that may be.
    pub block: Option<(Amount, f64)>,
    /// Share of damage taken that is dealt later, and over how long.
    pub defer: Option<(f64, f64)>,
    /// Share of the damage it takes for others, and for whom.
    pub redirect: Option<(f64, AllyPick, f64)>,
    /// Share of an ally's damage that heals this one, which ally, and how near they must be.
    pub ally_vamp: Option<(f64, AllyPick, f64)>,
    /// Most shield that healing past full health keeps.
    pub overheal: Option<Amount>,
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
    pub recharge: f64,
}

/// Leaves the fight for a while as health reaches a share.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stasis {
    pub source: u8,
    pub below: f64,
    pub seconds: f64,
    pub recharge: f64,
}

/// A second life, with this share of health.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Revive {
    pub share: f64,
    pub delay: f64,
    pub recharge: f64,
    /// There to be hit while it is away.
    pub exposed: bool,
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
            spell_shield: 0.0,
            stasis: Vec::new(),
            undying: (0.0, 0.0),
            revives: Vec::new(),
            reflect: Vec::new(),
            reflect_anti_heal: 0.0,
            take_kind: [1.0; 3],
            take_abilities: 1.0,
            block: None,
            defer: None,
            redirect: None,
            ally_vamp: None,
            overheal: None,
        }
    }
}
