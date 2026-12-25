use super::amount::Amount;
use crate::input::{AllyPick, Channel, ControlKind, StateKind};

/// One typed amount of damage.
#[derive(Clone, Debug)]
pub(crate) struct Hit {
    pub kind: usize,
    pub amount: Amount,
}

/// An ability ready to run.
#[derive(Clone, Debug, Default)]
pub(crate) struct Cast {
    /// Position in `Fighter::abilities`.
    pub source: u8,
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
    /// Casts that one use counts as (its recasts included).
    pub casts: f64,
    pub strikes: Vec<Hit>,
    pub over_time: Vec<Hit>,
    pub over_seconds: f64,
    pub empowers: Vec<Hit>,
    pub attacks: f64,
    pub controls: Vec<(ControlKind, f64)>,
    pub slows: Vec<(f64, f64)>,
    pub self_aid: Aid,
    pub ally_aid: Aid,
    pub pick: Option<AllyPick>,
    /// Modifiers put on the enemies hit.
    pub foe_mods: Vec<u16>,
    pub on_hit: f64,
    pub resets_attack: bool,
    pub channel: Option<Channel>,
    pub waits: Waits,
}

/// What a cast waits for before it goes off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Waits {
    /// An enemy within its reach.
    #[default]
    Foe,
    /// Either side in reach: raised stats pay off in attacking as much as in defending.
    Fight,
    /// Being under fire.
    Threat,
    /// Being under fire with someone short of cover.
    Wound,
}

impl Cast {
    /// Multiplies all the damage of the ability by `by`.
    pub fn finish(&mut self, by: f64) {
        let hits = self
            .strikes
            .iter_mut()
            .chain(&mut self.over_time)
            .chain(&mut self.empowers);
        for hit in hits {
            hit.amount = hit.amount.scaled(by);
        }
    }
}

/// What one cast gives to someone on the caster's side.
#[derive(Clone, Debug, Default)]
pub(crate) struct Aid {
    pub heal: Option<Amount>,
    /// Amount, seconds and whether it only takes magic damage.
    pub shields: Vec<(Amount, f64, bool)>,
    pub mods: Vec<u16>,
    pub states: Vec<(StateKind, f64)>,
}

impl Aid {
    pub fn is_empty(&self) -> bool {
        self.heal.is_none()
            && self.shields.is_empty()
            && self.mods.is_empty()
            && self.states.is_empty()
    }
}

/// What a modifier changes on whom it sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ModStat {
    AttackDamage,
    AbilityPower,
    AttackSpeed,
    MoveSpeed,
    Armor,
    MagicResist,
    Reduction,
    Damage,
    Range,
    ArmorCut,
    MagicCut,
}

/// A temporary change of attributes some ability puts on allies or enemies.
#[derive(Clone, Debug)]
pub(crate) struct Mod {
    pub stat: ModStat,
    pub value: Amount,
    pub seconds: f64,
}
