use super::amount::Amount;
use super::cast::Damage;
use crate::input::{Bonus, Condition};

/// The lasting effects of one fighter, lowered to the few mechanics the simulation runs.
#[derive(Clone, Debug)]
pub(crate) struct Perks {
    pub on_hit: Damage,
    pub after_cast: Vec<Proc>,
    pub stacks: Vec<Stack>,
    pub amps: Vec<(f64, Condition)>,
    pub execute_below: f64,
    pub shred_armor: f64,
    pub shred_magic: f64,
    pub shred_stacks: f64,
    /// Share of damage that still gets through: 1.0 means no reduction.
    pub take_all: f64,
    pub take_attacks: f64,
    pub take_crit: f64,
    pub lifelines: Vec<Lifeline>,
    pub stasis: Vec<Trigger>,
    /// Trigger of the revive and the share of health it brings back.
    pub revive: Option<(Trigger, f64)>,
    pub anti_heal_seconds: f64,
    pub slow_on_hit: Option<(f64, f64)>,
    /// Share of extra speed and the seconds from the start it lasts.
    pub speed: Vec<(f64, f64)>,
    pub reflect: Damage,
    pub reflect_anti_heal: f64,
}

/// Something that happens once, as health reaches a share.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Trigger {
    pub below: f64,
    /// Seconds of shield or stasis, or of delay before coming back.
    pub seconds: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Lifeline {
    pub trigger: Trigger,
    pub shield: Amount,
    pub heal: Amount,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Proc {
    pub damage: Damage,
    pub recharge: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Stack {
    pub per_attack: f64,
    pub per_second: f64,
    pub max: f64,
    pub each: Bonus,
}

impl Default for Perks {
    fn default() -> Self {
        Self {
            on_hit: Damage::default(),
            after_cast: Vec::new(),
            stacks: Vec::new(),
            amps: Vec::new(),
            execute_below: 0.0,
            shred_armor: 0.0,
            shred_magic: 0.0,
            shred_stacks: 0.0,
            take_all: 1.0,
            take_attacks: 1.0,
            take_crit: 1.0,
            lifelines: Vec::new(),
            stasis: Vec::new(),
            revive: None,
            anti_heal_seconds: 0.0,
            slow_on_hit: None,
            speed: Vec::new(),
            reflect: Damage::default(),
            reflect_anti_heal: 0.0,
        }
    }
}
